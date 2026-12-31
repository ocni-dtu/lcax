use crate::ilcd::ilcd::{Anie, DataSetName, Exchange, LCIAResult, ModuleAnie, ILCD};
use chrono::NaiveDate;
use lcax_core::country::Country;
use lcax_core::utils::get_version;
use lcax_core::value::AnyValue;
use lcax_models::epd::{Standard, SubType, EPD};
use lcax_models::life_cycle_base::{ImpactCategory, ImpactCategoryKey, Impacts, LifeCycleModule};
use lcax_models::shared::{Conversion, MetaData, Unit};
use serde_json::Error;
use std::collections::{BTreeMap, HashMap};

const ALL_MODULES: [&str; 18] = [
    "a1", "a2", "a3", "a1-a3", "a4", "a5", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "c1", "c2",
    "c3", "c4", "d",
];

pub fn parse_ilcd(data: &str) -> Result<EPD, Error> {
    let ilcd_epd: ILCD = serde_json::from_str(data)?;
    epd_from_ilcd(ilcd_epd, None)
}

/// Losslessly parse all named `epd:scenario` branches declared or referenced in an ILCD+EPD payload.
pub fn parse_ilcd_scenarios(data: &str) -> Result<BTreeMap<String, EPD>, Error> {
    let raw_check: ILCD = serde_json::from_str(data)?;
    let names = raw_check.all_scenario_names();
    let mut out = BTreeMap::new();
    for sc in names {
        let ilcd_epd: ILCD = serde_json::from_str(data)?;
        out.insert(sc.clone(), epd_from_ilcd(ilcd_epd, Some(sc.as_str()))?);
    }
    Ok(out)
}

fn normalized_scenario(scen: &Option<String>) -> Option<&str> {
    scen.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

fn epd_from_ilcd(ilcd_epd: ILCD, target_scenario: Option<&str>) -> Result<EPD, Error> {
    let active_scenarios = ilcd_epd.active_scenarios_for(target_scenario);
    let generic_anie = Anie {
        value: Some("Generic".to_string()),
        name: "subType".to_string(),
    };
    let subtype = match ilcd_epd
        .modelling_and_validation
        .lci_method_and_allocation
        .as_ref()
        .and_then(|lci| lci.other.as_ref())
    {
        Some(other) => match other.anies.iter().find(|&anie| anie.name == "subType") {
            Some(subtype) => subtype.clone(),
            None => generic_anie,
        },
        None => generic_anie,
    };

    let comment = collect_comment(&ilcd_epd);

    let mut impacts =
        collect_from_lcia_result(&ilcd_epd.lcia_results.lcia_result, &active_scenarios);

    let (declared_unit, conversions) = collect_from_exchanges(
        &ilcd_epd.exchanges.exchange,
        &mut impacts,
        &active_scenarios,
    );

    Ok(EPD {
        id: ilcd_epd
            .process_information
            .data_set_information
            .uuid
            .clone(),
        name: get_name(&ilcd_epd.process_information.data_set_information.name),
        version: ilcd_epd.version.clone(),
        declared_unit,
        reference_service_life: None,
        conversions: Some(conversions),
        standard: get_ilcd_standard(&ilcd_epd),
        comment,
        meta_data: Some(MetaData::from([(
            "format_version".to_string(),
            Some(AnyValue::String(get_version())),
        )])),
        source: None,
        published_date: get_date(&ilcd_epd.process_information.time.reference_year),
        valid_until: get_date(&ilcd_epd.process_information.time.data_set_valid_until),
        location: Country::from(
            ilcd_epd
                .process_information
                .geography
                .location_of_operation_supply_or_production
                .location
                .as_str(),
        ),
        subtype: SubType::from(&subtype.value),
        impacts,
    })
}

fn get_date(year: &i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(*year, 1, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(1970, 1, 1).unwrap())
}

fn parse_module_key(raw: &str) -> Option<LifeCycleModule> {
    match raw {
        "a1-a3" => Some(LifeCycleModule::A1A3),
        "a4" => Some(LifeCycleModule::A4),
        "a5" => Some(LifeCycleModule::A5),
        "b1" => Some(LifeCycleModule::B1),
        "b2" => Some(LifeCycleModule::B2),
        "b3" => Some(LifeCycleModule::B3),
        "b4" => Some(LifeCycleModule::B4),
        "b5" => Some(LifeCycleModule::B5),
        "b6" => Some(LifeCycleModule::B6),
        "b7" => Some(LifeCycleModule::B7),
        "c1" => Some(LifeCycleModule::C1),
        "c2" => Some(LifeCycleModule::C2),
        "c3" => Some(LifeCycleModule::C3),
        "c4" => Some(LifeCycleModule::C4),
        "d" => Some(LifeCycleModule::D),
        _ => None,
    }
}

fn impact_category_from_anies(anies: &[ModuleAnie], active_scenarios: &[String]) -> ImpactCategory {
    let mut unscoped: HashMap<String, f64> = HashMap::new();
    let mut named: HashMap<String, Vec<(&str, Option<f64>)>> = HashMap::new();

    for anie in anies {
        let Some(module_str) = &anie.module else {
            continue;
        };
        let m_low = module_str.trim().to_ascii_lowercase();
        if !ALL_MODULES.contains(&m_low.as_str()) {
            continue;
        }
        let num_opt = anie.value.as_ref().and_then(|v| f64::try_from(v).ok());
        match normalized_scenario(&anie.scenario) {
            None => {
                if let Some(v) = num_opt {
                    unscoped.entry(m_low).or_insert(v);
                }
            }
            Some(sc) => {
                named.entry(m_low).or_default().push((sc, num_opt));
            }
        }
    }

    let mut resolved: HashMap<&str, f64> = HashMap::new();
    for &m in &ALL_MODULES {
        let nlist = named.get(m);
        let chosen: Option<f64> = if m == "d" {
            // EN 15804+A2 / OEKOBAUDAT Manual p. 19 fn. 12 feeding-phase split:
            // unscoped D represents D/A5 (scenario-invariant installation/packaging recovery),
            // while scenario-scoped D represents D_EoL(S_k) from C3/C4.
            let u_d = unscoped.get("d").copied();
            let mut s_d: Option<f64> = None;
            if let Some(entries) = nlist {
                for act in active_scenarios {
                    if let Some(v) = entries
                        .iter()
                        .filter(|(sc, _)| *sc == act.as_str())
                        .find_map(|(_, v)| *v)
                    {
                        s_d = Some(s_d.unwrap_or(0.0) + v);
                    }
                }
            }
            match (u_d, s_d) {
                (Some(u), Some(s)) => Some(u + s),
                (None, Some(s)) => Some(s),
                (Some(u), None) => Some(u),
                (None, None) => None,
            }
        } else if let Some(entries) = nlist {
            let mut matched_act = false;
            let mut val = None;
            for act in active_scenarios {
                if entries.iter().any(|(sc, _)| *sc == act.as_str()) {
                    matched_act = true;
                    val = entries
                        .iter()
                        .filter(|(sc, _)| *sc == act.as_str())
                        .find_map(|(_, v)| *v);
                    break;
                }
            }
            if matched_act {
                val
            } else {
                unscoped.get(m).copied()
            }
        } else {
            unscoped.get(m).copied()
        };
        if let Some(v) = chosen {
            resolved.insert(m, v);
        }
    }

    if !resolved.contains_key("a1-a3")
        && (resolved.contains_key("a1")
            || resolved.contains_key("a2")
            || resolved.contains_key("a3"))
    {
        let sum_a123 = resolved.get("a1").copied().unwrap_or(0.0)
            + resolved.get("a2").copied().unwrap_or(0.0)
            + resolved.get("a3").copied().unwrap_or(0.0);
        resolved.insert("a1-a3", sum_a123);
    }

    let mut category = ImpactCategory::new();
    for (&m, &v) in &resolved {
        if let Some(lc_mod) = parse_module_key(m) {
            category.insert(lc_mod, Some(v));
        }
    }
    category
}

fn get_ilcd_standard(helper: &ILCD) -> Standard {
    for compliance in &helper
        .modelling_and_validation
        .compliance_declarations
        .compliance
    {
        for description in &compliance.reference_to_compliance_system.short_description {
            if let Some(val) = &description.value {
                match Standard::from(val) {
                    Standard::UNKNOWN => continue,
                    standard => return standard,
                }
            }
        }
    }

    Standard::UNKNOWN
}

fn get_converted_unit(unit_value: &String) -> Unit {
    let value = unit_value
        .split("/")
        .collect::<Vec<&str>>()
        .first()
        .unwrap()
        .to_string();
    Unit::from(&value)
}

fn get_ilcd_conversion(exchange: &Exchange) -> Vec<Conversion> {
    let mut conversions: Vec<Conversion> = vec![];

    match &exchange.material_properties {
        Some(material_properties) => {
            for material_property in material_properties {
                let value = material_property.value.parse().unwrap_or_else(|_| 1.0);
                conversions.push(Conversion {
                    value,
                    to: get_converted_unit(&material_property.unit),
                    meta_data: Some((*material_property).clone().into()),
                })
            }
        }
        _ => return conversions,
    }

    conversions
}

fn get_ilcd_declared_unit(exchange: &Exchange) -> Unit {
    if let Some(fps) = exchange.flow_properties.as_ref() {
        for flow_property in fps {
            match (
                flow_property.reference_flow_property,
                &flow_property.reference_unit,
            ) {
                (Some(true), Some(reference_unit)) => {
                    return Unit::from(reference_unit);
                }
                _ => continue,
            }
        }
    }

    Unit::UNKNOWN
}

fn is_excluded_iobc_description(value: &str) -> bool {
    let low = value.trim().to_ascii_lowercase();
    let low_de = value.trim().to_lowercase();
    low.contains("gwp-ghg")
        || low.contains("gwp-iobc")
        || low.contains("except emissions and uptake of biogenic carbon")
        || low.contains("ausser emissionen und aufnahme von biogenem")
        || low_de.contains("außer emissionen und aufnahme von biogenem")
        || low.contains("ohne emissionen und aufnahme von biogenem")
}

fn merge_impact_category(impacts: &mut Impacts, key: ImpactCategoryKey, incoming: ImpactCategory) {
    if let Some(mut existing) = impacts.get(&key).cloned() {
        for (lc_mod, val_opt) in incoming.iter() {
            let already_populated = existing.get(lc_mod).and_then(|v| *v).is_some();
            if !already_populated && (val_opt.is_some() || existing.get(lc_mod).is_none()) {
                existing.insert(lc_mod.clone(), *val_opt);
            }
        }
        impacts.insert(key, existing);
    } else {
        impacts.insert(key, incoming);
    }
}

fn is_excluded_lcia_method(lr: &LCIAResult) -> bool {
    if let Some(uid) = lr.reference_to_lcia_method_dataset.ref_object_id.as_deref() {
        if uid
            .trim()
            .eq_ignore_ascii_case("fb774615-0575-45de-9a89-1ded92f19770")
        {
            return true;
        }
    }
    lr.reference_to_lcia_method_dataset
        .short_description
        .iter()
        .filter_map(|d| d.value.as_deref())
        .any(is_excluded_iobc_description)
}

fn match_lcia_uuid(uid: &str) -> Option<ImpactCategoryKey> {
    match uid.trim().to_ascii_lowercase().as_str() {
        "6a37f984-a4b3-458a-a20a-64418c145fa2"
        | "a7ea142a-9749-11ed-a8fc-0242ac120002"
        | "77e416eb-a363-4258-a04e-171d843a6460" => Some(ImpactCategoryKey::GWP),
        "5f635281-343e-44fb-83df-1971b155e6b6" | "a7ea19c0-9749-11ed-a8fc-0242ac120002" => {
            Some(ImpactCategoryKey::GWP_FOS)
        }
        "2356e1ab-0185-4db5-86e5-16de51c7485c" | "a7ea186c-9749-11ed-a8fc-0242ac120002" => {
            Some(ImpactCategoryKey::GWP_BIO)
        }
        "4331bbdb-978a-490d-8707-eeb047f01a55" | "a7ea1ae2-9749-11ed-a8fc-0242ac120002" => {
            Some(ImpactCategoryKey::GWP_LUL)
        }
        "b5c629d6-def3-11e6-bf01-fe55135034f3" | "06dcd26f-025f-401a-a7c1-5e457eb54637" => {
            Some(ImpactCategoryKey::ODP)
        }
        "b5c611c6-def3-11e6-bf01-fe55135034f3" | "b4274add-93b7-4905-a5e4-2e878c4e4216" => {
            Some(ImpactCategoryKey::AP)
        }
        "f58827d0-b407-4ec6-be75-8b69efb98a0f" => Some(ImpactCategoryKey::EP),
        "b53ec18f-7377-4ad3-86eb-cc3f4f276b2b" => Some(ImpactCategoryKey::EP_FW),
        "b5c619fa-def3-11e6-bf01-fe55135034f3" => Some(ImpactCategoryKey::EP_MAR),
        "b5c614d2-def3-11e6-bf01-fe55135034f3" => Some(ImpactCategoryKey::EP_TER),
        "b5c610fe-def3-11e6-bf01-fe55135034f3" | "1e84a202-dae6-42aa-9e9d-71ea48b8be00" => {
            Some(ImpactCategoryKey::POCP)
        }
        "b2ad6494-c78d-11e6-9d9d-cec0c932ce01" | "f7c73bb9-ab1a-4249-9c6d-379a0de6f67e" => {
            Some(ImpactCategoryKey::ADPE)
        }
        "b2ad6110-c78d-11e6-9d9d-cec0c932ce01" | "804ebcdf-309d-4098-8ed8-fdaf2f389981" => {
            Some(ImpactCategoryKey::ADPF)
        }
        "b2ad66ce-c78d-11e6-9d9d-cec0c932ce01" => Some(ImpactCategoryKey::WDP),
        "b5c602c6-def3-11e6-bf01-fe55135034f3" => Some(ImpactCategoryKey::PM),
        "b5c632be-def3-11e6-bf01-fe55135034f3" => Some(ImpactCategoryKey::IRP),
        "ee1082d1-b0f7-43ca-a1f0-21e2a4a74511" | "05316e7a-b254-4bea-9cf0-6bf33eb5c630" => {
            Some(ImpactCategoryKey::ETP_FW)
        }
        "2299222a-bbd8-474f-9d4f-4dd1f18aea7c" => Some(ImpactCategoryKey::HTP_C),
        "3af763a5-b7a1-48c9-9cee-1f223481fcef" | "7cfdcfcf-b222-4b26-888a-a55f9fbf7ac8" => {
            Some(ImpactCategoryKey::HTP_NC)
        }
        "b2ad6890-c78d-11e6-9d9d-cec0c932ce01" => Some(ImpactCategoryKey::SQP),
        _ => None,
    }
}

fn match_lcia_description(value: &str) -> Option<ImpactCategoryKey> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let low = trimmed.to_ascii_lowercase();
    if is_excluded_iobc_description(trimmed) {
        return None;
    }
    if value.contains("(GWP)")
        || value.contains("(GWP-total)")
        || value.contains("(GWPtotal)")
        || value.contains("(GWP-T)")
        || low == "gwp-total"
        || low == "gwp"
        || low == "climate change"
        || (low.contains("climate change")
            && low.contains("total")
            && !low.contains("fossil")
            && !low.contains("biogenic")
            && !low.contains("land use"))
    {
        Some(ImpactCategoryKey::GWP)
    } else if value.contains("(GWP-fossil)")
        || value.contains("(GWP-f)")
        || low == "gwp-fossil"
        || (low.contains("climate change") && low.contains("fossil"))
    {
        Some(ImpactCategoryKey::GWP_FOS)
    } else if value.contains("(GWP-biogenic)")
        || value.contains("( GWP-biogenic)")
        || value.contains("(GWP-b)")
        || low == "gwp-biogenic"
        || (low.contains("climate change") && low.contains("biogenic"))
    {
        Some(ImpactCategoryKey::GWP_BIO)
    } else if value.contains("(GWP-luluc)")
        || low == "gwp-luluc"
        || (low.contains("climate change") && low.contains("land use"))
    {
        Some(ImpactCategoryKey::GWP_LUL)
    } else if value.contains("(ODP)") || low == "odp" || low == "ozone depletion" {
        Some(ImpactCategoryKey::ODP)
    } else if value.contains("(AP)") || low == "ap" || low == "acidification" {
        Some(ImpactCategoryKey::AP)
    } else if value.contains("(EP)") || low == "ep" {
        Some(ImpactCategoryKey::EP)
    } else if value.contains("(EP-freshwater)")
        || value.contains("(EP_freshwater)")
        || low == "ep-freshwater"
        || low == "ep_freshwater"
        || low == "eutrophication, freshwater"
    {
        Some(ImpactCategoryKey::EP_FW)
    } else if value.contains("(EP-marine)")
        || value.contains("(EP_marine)")
        || low == "ep-marine"
        || low == "ep_marine"
        || low == "eutrophication, marine"
    {
        Some(ImpactCategoryKey::EP_MAR)
    } else if value.contains("(EP-terrestrial)")
        || value.contains("(EP_terrestrial)")
        || low == "ep-terrestrial"
        || low == "ep_terrestrial"
        || low == "eutrophication, terrestrial"
    {
        Some(ImpactCategoryKey::EP_TER)
    } else if value.contains("(POCP)") || low == "pocp" || low == "photochemical ozone formation" {
        Some(ImpactCategoryKey::POCP)
    } else if value.contains("(WDP)") || low == "wdp" || low == "water use" {
        Some(ImpactCategoryKey::WDP)
    } else if value.contains("(PM)") || low == "pm" || low == "particulate matter" {
        Some(ImpactCategoryKey::PM)
    } else if value.contains("(IRP)")
        || value.contains("(IR)")
        || low == "irp"
        || low.starts_with("ionising radiation")
    {
        Some(ImpactCategoryKey::IRP)
    } else if value.contains("(ADPE)")
        || low == "adpe"
        || low == "adp-minerals&metals"
        || low == "resource use, minerals and metals"
    {
        Some(ImpactCategoryKey::ADPE)
    } else if value.contains("(ADPF)")
        || low == "adpf"
        || low == "adp-fossil"
        || low == "resource use, fossils"
    {
        Some(ImpactCategoryKey::ADPF)
    } else if value.contains("(ETP-fw)") || low == "etp-fw" || low == "ecotoxicity, freshwater" {
        Some(ImpactCategoryKey::ETP_FW)
    } else if value.contains("(HTP-c)") || low == "htp-c" || low == "human toxicity, cancer" {
        Some(ImpactCategoryKey::HTP_C)
    } else if value.contains("(HTP-nc)") || low == "htp-nc" || low == "human toxicity, non-cancer" {
        Some(ImpactCategoryKey::HTP_NC)
    } else if value.contains("(SQP)") || low == "sqp" || low == "land use" {
        Some(ImpactCategoryKey::SQP)
    } else {
        None
    }
}

fn collect_from_lcia_result(lcia_result: &[LCIAResult], active_scenarios: &[String]) -> Impacts {
    let mut impacts = Impacts::new();

    for lr in lcia_result {
        if is_excluded_lcia_method(lr) {
            continue;
        }
        let mut desc_keys: Vec<ImpactCategoryKey> = Vec::new();
        for description in &lr.reference_to_lcia_method_dataset.short_description {
            if let Some(val) = &description.value {
                if let Some(k) = match_lcia_description(val) {
                    if !desc_keys.contains(&k) {
                        desc_keys.push(k);
                    }
                }
            }
        }
        let uuid_key = lr
            .reference_to_lcia_method_dataset
            .ref_object_id
            .as_deref()
            .and_then(match_lcia_uuid);
        let matched_key = if desc_keys.len() == 1 {
            Some(desc_keys[0].clone())
        } else {
            uuid_key.or_else(|| desc_keys.first().cloned())
        };

        if let Some(k) = matched_key {
            let impact_value = impact_category_from_anies(&lr.other.anies, active_scenarios);
            merge_impact_category(&mut impacts, k, impact_value);
        }
    }

    impacts
}

fn match_flow_uuid(uid: &str) -> Option<ImpactCategoryKey> {
    match uid.trim().to_ascii_lowercase().as_str() {
        "20f32be5-0398-4288-9b6d-accddd195317" => Some(ImpactCategoryKey::PERE),
        "fb3ec0de-548d-4508-aea5-00b73bf6f702" => Some(ImpactCategoryKey::PERM),
        "53f97275-fa8a-4cdd-9024-65936002acd0" => Some(ImpactCategoryKey::PERT),
        "ac857178-2b45-46ec-892a-a9a4332f0372" => Some(ImpactCategoryKey::PENRE),
        "1421caa0-679d-4bf4-b282-0eb850ccae27" => Some(ImpactCategoryKey::PENRM),
        "06159210-646b-4c8d-8583-da9b3b95a6c1" => Some(ImpactCategoryKey::PENRT),
        "c6a1f35f-2d09-4f54-8dfb-97e502e1ce92" => Some(ImpactCategoryKey::SM),
        "64333088-a55f-4aa2-9a31-c10b07816787" => Some(ImpactCategoryKey::RSF),
        "89def144-d39a-4287-b86f-efde453ddcb2" => Some(ImpactCategoryKey::NRSF),
        "3cf952c8-f3a4-461d-8c96-96456ca62246" => Some(ImpactCategoryKey::FW),
        "430f9e0f-59b2-46a0-8e0d-55e0e84948fc" => Some(ImpactCategoryKey::HWD),
        "b29ef66b-e286-4afa-949f-62f1a7b4d7fa" => Some(ImpactCategoryKey::NHWD),
        "3449546e-52ad-4b39-b809-9fb77cea8ff6" => Some(ImpactCategoryKey::RWD),
        "a2b32f97-3fc7-4af2-b209-525bc6426f33" => Some(ImpactCategoryKey::CRU),
        "d7fe48a5-4103-49c8-9aae-b0b5dfdbd6ae" => Some(ImpactCategoryKey::MRF),
        "59a9181c-3aaf-46ee-8b13-2b3723b6e447" => Some(ImpactCategoryKey::MER),
        "4da0c987-2b76-40d6-9e9e-82a017aaaf29" => Some(ImpactCategoryKey::EEE),
        "98daf38a-7a79-46d3-9a37-2b7bd0955810" => Some(ImpactCategoryKey::EET),
        _ => None,
    }
}

fn match_exchange_description(desc: &str) -> Option<ImpactCategoryKey> {
    let trimmed = desc.trim();
    if trimmed.is_empty() {
        return None;
    }
    let low = trimmed.to_ascii_lowercase();
    if desc.contains("(PERE)") || low == "pere" {
        Some(ImpactCategoryKey::PERE)
    } else if desc.contains("(PERM)") || low == "perm" {
        Some(ImpactCategoryKey::PERM)
    } else if desc.contains("(PERT)") || low == "pert" {
        Some(ImpactCategoryKey::PERT)
    } else if desc.contains("(PENRE)") || low == "penre" {
        Some(ImpactCategoryKey::PENRE)
    } else if desc.contains("(PENRM)") || low == "penrm" {
        Some(ImpactCategoryKey::PENRM)
    } else if desc.contains("(PENRT)") || low == "penrt" {
        Some(ImpactCategoryKey::PENRT)
    } else if desc.contains("(SM)") || low == "sm" {
        Some(ImpactCategoryKey::SM)
    } else if desc.contains("(NRSF)") || low == "nrsf" {
        Some(ImpactCategoryKey::NRSF)
    } else if desc.contains("(RSF)")
        || low == "rsf"
        || (desc.contains("(SF)") && (low.contains("renewable") || low.contains("erneuerbare")))
    {
        Some(ImpactCategoryKey::RSF)
    } else if desc.contains("(FW)") || low == "fw" {
        Some(ImpactCategoryKey::FW)
    } else if desc.contains("(NHWD)") || low == "nhwd" {
        Some(ImpactCategoryKey::NHWD)
    } else if desc.contains("(HWD)") || low == "hwd" {
        Some(ImpactCategoryKey::HWD)
    } else if desc.contains("(RWD)") || low == "rwd" {
        Some(ImpactCategoryKey::RWD)
    } else if desc.contains("(CRU)") || low == "cru" {
        Some(ImpactCategoryKey::CRU)
    } else if desc.contains("(MFR)")
        || desc.contains("(MRF)")
        || trimmed.ends_with("(MFR")
        || trimmed.ends_with("(MRF")
        || low == "mfr"
        || low == "mrf"
    {
        Some(ImpactCategoryKey::MRF)
    } else if desc.contains("(MER)") || low == "mer" {
        Some(ImpactCategoryKey::MER)
    } else if desc.contains("(EEE)") || low == "eee" {
        Some(ImpactCategoryKey::EEE)
    } else if desc.contains("(EET)") || low == "eet" {
        Some(ImpactCategoryKey::EET)
    } else {
        None
    }
}

fn collect_from_exchanges(
    exchanges: &[Exchange],
    impacts: &mut Impacts,
    active_scenarios: &[String],
) -> (Unit, Vec<Conversion>) {
    let mut declared_unit = Unit::UNKNOWN;
    let mut conversions: Vec<Conversion> = vec![];

    for exchange in exchanges {
        match exchange.reference_flow {
            Some(true) => {
                declared_unit = get_ilcd_declared_unit(exchange);
                conversions = get_ilcd_conversion(exchange);
            }
            _ => {
                let Some(anies) = &exchange.other else {
                    continue;
                };
                let mut matched_key = exchange
                    .reference_to_flow_data_set
                    .ref_object_id
                    .as_deref()
                    .and_then(match_flow_uuid);
                if matched_key.is_none() {
                    for description in &exchange.reference_to_flow_data_set.short_description {
                        if let Some(val) = &description.value {
                            if let Some(k) = match_exchange_description(val) {
                                matched_key = Some(k);
                                break;
                            }
                        }
                    }
                }
                if let Some(k) = matched_key {
                    merge_impact_category(
                        impacts,
                        k,
                        impact_category_from_anies(&anies.anies, active_scenarios),
                    );
                }
            }
        }
    }

    (declared_unit, conversions)
}

fn get_name(base_name: &DataSetName) -> String {
    match base_name.base_name.first() {
        Some(name) if name.value.is_some() => name.value.clone().unwrap(),
        _ => "".to_string(),
    }
}

fn collect_comment(epd: &ILCD) -> Option<String> {
    let mut comment = None;
    if let Some(general_comments) = &epd.process_information.data_set_information.general_comment {
        comment = match general_comments.iter().find(|comment| comment.lang == "en") {
            Some(comment) => comment.value.clone(),
            None if !general_comments.is_empty() => general_comments[0].value.clone(),
            None => None,
        };
    }
    if comment.is_none() {
        if let Some(technology) = &epd.process_information.technology {
            comment = match technology
                .description
                .iter()
                .find(|comment| comment.lang == "en")
            {
                Some(comment) => comment.value.clone(),
                None if !technology.description.is_empty() => {
                    technology.description[0].value.clone()
                }
                None => None,
            };
        }
    }

    comment
}
