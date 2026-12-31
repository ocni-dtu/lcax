use lcax_core::value::AnyValue;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
#[allow(dead_code)]
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ILCD {
    pub process_information: ProcessInformation,
    pub modelling_and_validation: ModellingAndValidation,
    pub exchanges: Exchanges,
    #[serde(alias = "LCIAResults")]
    pub lcia_results: LCIAResults,
    #[serde(default)]
    pub version: String,
}

impl ILCD {
    fn header_scenario_defs(&self) -> Vec<(String, Option<String>, bool)> {
        let mut out: Vec<(String, Option<String>, bool)> = Vec::new();
        if let Some(other) = &self.process_information.data_set_information.other {
            for item in &other.anies {
                if let Some(arr) = item.get("scenario").and_then(Value::as_array) {
                    for sc in arr {
                        if let Some(nm) = sc
                            .get("name")
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                        {
                            let grp = sc
                                .get("group")
                                .and_then(Value::as_str)
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(str::to_string);
                            let is_def = sc.get("default").and_then(Value::as_bool) == Some(true);
                            out.push((nm.to_string(), grp, is_def));
                        }
                    }
                }
            }
        }
        out
    }

    fn referenced_scenario_names(&self) -> Vec<String> {
        let mut refs: Vec<String> = Vec::new();
        for lr in &self.lcia_results.lcia_result {
            for a in &lr.other.anies {
                if a.module.is_some() {
                    if let Some(sc) = a
                        .scenario
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                    {
                        if !refs.iter().any(|x| x == sc) {
                            refs.push(sc.to_string());
                        }
                    }
                }
            }
        }
        for ex in &self.exchanges.exchange {
            if let Some(other) = &ex.other {
                for a in &other.anies {
                    if a.module.is_some() {
                        if let Some(sc) = a
                            .scenario
                            .as_deref()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                        {
                            if !refs.iter().any(|x| x == sc) {
                                refs.push(sc.to_string());
                            }
                        }
                    }
                }
            }
        }
        refs
    }

    fn per_group_default_scenarios(&self) -> Vec<(String, Option<String>)> {
        let hdr = self.header_scenario_defs();
        if hdr.is_empty() {
            return Vec::new();
        }
        let mut groups: Vec<Option<String>> = Vec::new();
        for (_, grp, _) in &hdr {
            if !groups.iter().any(|g| g == grp) {
                groups.push(grp.clone());
            }
        }
        let any_explicit_def = hdr.iter().any(|(_, _, is_def)| *is_def);
        if !any_explicit_def && groups.len() <= 1 {
            return Vec::new();
        }
        let refs = self.referenced_scenario_names();
        let mut out: Vec<(String, Option<String>)> = Vec::new();
        for grp in groups {
            let chosen = hdr
                .iter()
                .find(|(_, g, is_def)| g == &grp && *is_def)
                .map(|(nm, _, _)| nm.clone())
                .or_else(|| {
                    refs.iter().find_map(|r| {
                        hdr.iter()
                            .find(|(nm, g, _)| g == &grp && nm == r)
                            .map(|(nm, _, _)| nm.clone())
                    })
                })
                .or_else(|| {
                    hdr.iter()
                        .find(|(_, g, _)| g == &grp)
                        .map(|(nm, _, _)| nm.clone())
                });
            if let Some(nm) = chosen {
                if !out.iter().any(|(x, _)| x == &nm) {
                    out.push((nm, grp));
                }
            }
        }
        out
    }

    /// Extract declared default scenario name(s) (`epd:default="true"`) per orthogonal group from
    /// `processInformation.dataSetInformation.other.anies[].scenario[]`, resolving per-group
    /// defaults across multi-group headers even when a subset of groups omits `default: true`, and
    /// falling back on single-group/ungrouped datasets without `default: true` to the first
    /// referenced or declared scenario (such as undeclared `S0` baseline mixes). Guarantees
    /// cross-indicator scenario consistency and `parse_ilcd == parse_ilcd_scenarios[default]`.
    pub fn declared_default_scenarios(&self) -> Vec<String> {
        let pg = self.per_group_default_scenarios();
        if !pg.is_empty() {
            return pg.into_iter().map(|(nm, _)| nm).collect();
        }
        if let Some(first_ref) = self.referenced_scenario_names().into_iter().next() {
            return vec![first_ref];
        }
        if let Some((nm, _, _)) = self.header_scenario_defs().into_iter().next() {
            return vec![nm];
        }
        Vec::new()
    }

    /// Compute the effective active scenario list for default parsing (`None`) or a specific named
    /// scenario branch (`Some(wanted)`), preserving `default: true` scenarios of orthogonal groups
    /// so `active_scenarios_for(None) == active_scenarios_for(Some(&declared_default_scenarios()[0]))`.
    pub fn active_scenarios_for(&self, target_scenario: Option<&str>) -> Vec<String> {
        match target_scenario {
            None => self.declared_default_scenarios(),
            Some(wanted) => {
                let hdr = self.header_scenario_defs();
                let mut res = vec![wanted.to_string()];
                let hit = hdr
                    .iter()
                    .find(|(nm, _, is_def)| nm == wanted && *is_def)
                    .or_else(|| hdr.iter().find(|(nm, _, _)| nm == wanted));
                if let Some((_, wanted_grp, _)) = hit {
                    for (def_nm, def_grp) in self.per_group_default_scenarios() {
                        if &def_grp != wanted_grp && !res.iter().any(|x| x == &def_nm) {
                            res.push(def_nm);
                        }
                    }
                }
                res
            }
        }
    }

    /// Collect all declared and referenced named scenarios in deterministic order.
    pub fn all_scenario_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for (nm, _, _) in self.header_scenario_defs() {
            if !names.iter().any(|x| x == &nm) {
                names.push(nm);
            }
        }
        for lr in &self.lcia_results.lcia_result {
            for a in &lr.other.anies {
                if let Some(sc) = a
                    .scenario
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    if !names.iter().any(|x| x == sc) {
                        names.push(sc.to_string());
                    }
                }
            }
        }
        for ex in &self.exchanges.exchange {
            if let Some(other) = &ex.other {
                for a in &other.anies {
                    if let Some(sc) = a
                        .scenario
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                    {
                        if !names.iter().any(|x| x == sc) {
                            names.push(sc.to_string());
                        }
                    }
                }
            }
        }
        names
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exchanges {
    pub exchange: Vec<Exchange>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExchangeWire {
    pub reference_to_flow_data_set: ReferenceToDescription,
    pub mean_amount: Option<f64>,
    pub resulting_amount: Option<f64>,
    #[serde(alias = "dataSetInternalID")]
    pub data_set_internal_id: Option<u32>,
    pub reference_flow: Option<bool>,
    #[serde(alias = "resultingflowAmount")]
    pub resulting_flow_amount: Option<f64>,
    pub flow_properties: Option<Vec<FlowProperty>>,
    pub material_properties: Option<Vec<MaterialProperty>>,
    pub exchange_direction: Option<String>,
    #[serde(rename = "exchange direction", default)]
    pub exchange_direction_spaced: Option<String>,
    pub other: Option<LCIAAnies>,
}

#[derive(Deserialize)]
#[serde(from = "ExchangeWire")]
pub struct Exchange {
    pub reference_to_flow_data_set: ReferenceToDescription,
    pub mean_amount: Option<f64>,
    pub resulting_amount: Option<f64>,
    pub data_set_internal_id: Option<u32>,
    pub reference_flow: Option<bool>,
    pub resulting_flow_amount: Option<f64>,
    pub flow_properties: Option<Vec<FlowProperty>>,
    pub material_properties: Option<Vec<MaterialProperty>>,
    pub exchange_direction: Option<String>,
    pub other: Option<LCIAAnies>,
}

impl From<ExchangeWire> for Exchange {
    fn from(w: ExchangeWire) -> Self {
        Self {
            reference_to_flow_data_set: w.reference_to_flow_data_set,
            mean_amount: w.mean_amount,
            resulting_amount: w.resulting_amount,
            data_set_internal_id: w.data_set_internal_id,
            reference_flow: w.reference_flow,
            resulting_flow_amount: w.resulting_flow_amount,
            flow_properties: w.flow_properties,
            material_properties: w.material_properties,
            exchange_direction: w.exchange_direction.or(w.exchange_direction_spaced),
            other: w.other,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowProperty {
    #[serde(default)]
    pub name: Vec<ValueLang>,
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub mean_value: f64,
    pub reference_flow_property: Option<bool>,
    pub reference_unit: Option<String>,
    #[serde(alias = "unitGroupUUID")]
    pub unit_group_uuid: Option<String>,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MaterialProperty {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub unit: String,
    pub unit_description: Option<String>,
}

impl Into<HashMap<String, Option<AnyValue>>> for MaterialProperty {
    fn into(self) -> HashMap<String, Option<AnyValue>> {
        HashMap::from([
            ("name".to_string(), Some(AnyValue::from(self.name))),
            ("value".to_string(), Some(AnyValue::from(self.value))),
            ("unit".to_string(), Some(AnyValue::from(self.unit))),
            (
                "unit_description".to_string(),
                Some(AnyValue::from(self.unit_description)),
            ),
        ])
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModellingAndValidation {
    #[serde(alias = "LCIMethodAndAllocation", default)]
    pub lci_method_and_allocation: Option<LCIMethodAndAllocation>,
    pub compliance_declarations: ComplianceDeclarations,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComplianceDeclarations {
    pub compliance: Vec<Compliance>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Compliance {
    pub reference_to_compliance_system: ReferenceToDescription,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceToDescription {
    #[serde(default)]
    pub short_description: Vec<ValueLang>,
    #[serde(alias = "type", default)]
    pub _type: String,
    pub ref_object_id: Option<String>,
    pub version: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LCIAResults {
    #[serde(alias = "LCIAResult", default)]
    pub lcia_result: Vec<LCIAResult>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LCIAResult {
    #[serde(alias = "referenceToLCIAMethodDataSet")]
    pub reference_to_lcia_method_dataset: ReferenceToLCIAMethodDataSet,
    pub other: LCIAAnies,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LCIAAnies {
    #[serde(default)]
    pub anies: Vec<ModuleAnie>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleAnie {
    pub module: Option<String>,
    #[serde(default)]
    pub scenario: Option<String>,
    pub value: Option<AnieValue>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum AnieValue {
    ValueNumber(f64),
    ValueString(String),
    ValueObject(Value),
}

impl TryFrom<&AnieValue> for f64 {
    type Error = ();
    fn try_from(value: &AnieValue) -> Result<Self, Self::Error> {
        match value {
            AnieValue::ValueNumber(n) if n.is_finite() => Ok(*n),
            AnieValue::ValueNumber(_) => Err(()),
            AnieValue::ValueString(s) => s
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or(()),
            AnieValue::ValueObject(_) => Err(()),
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceToLCIAMethodDataSet {
    pub ref_object_id: Option<String>,
    #[serde(default)]
    pub short_description: Vec<ValueLang>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LCIMethodAndAllocation {
    pub other: Option<Anies>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Anies {
    #[serde(deserialize_with = "ok_or_default", default)]
    pub anies: Vec<Anie>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DataSetOther {
    #[serde(deserialize_with = "ok_or_default", default)]
    pub anies: Vec<Value>,
}

fn ok_or_default<'a, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: Deserialize<'a> + Default,
    D: Deserializer<'a>,
{
    let v: Value = Deserialize::deserialize(deserializer)?;
    Ok(T::deserialize(v).unwrap_or_default())
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Anie {
    #[serde(default)]
    pub name: String,
    #[serde(deserialize_with = "opt_string_or_none", default)]
    pub value: Option<String>,
}

fn opt_string_or_none<'a, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'a>,
{
    let v: Value = Deserialize::deserialize(deserializer)?;
    Ok(match v {
        Value::String(s) => Some(s),
        _ => None,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInformation {
    pub data_set_information: DataSetInformation,
    #[serde(default)]
    pub time: TimeData,
    #[serde(default)]
    pub geography: Geography,
    pub technology: Option<Technology>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Technology {
    #[serde(alias = "technologyDescriptionAndIncludedProcesses", default)]
    pub description: Vec<ValueLang>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Geography {
    pub location_of_operation_supply_or_production: LocationOfOperationSupplyOrProduction,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocationOfOperationSupplyOrProduction {
    #[serde(default)]
    pub location: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TimeData {
    pub reference_year: i32,
    pub data_set_valid_until: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSetInformation {
    #[serde(alias = "UUID")]
    pub uuid: String,
    pub name: DataSetName,
    pub general_comment: Option<Vec<ValueLang>>,
    #[serde(default)]
    pub other: Option<DataSetOther>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSetName {
    #[serde(default)]
    pub base_name: Vec<ValueLang>,
}

#[derive(Deserialize, Debug)]
pub struct ValueLang {
    pub value: Option<String>,
    #[serde(default)]
    pub lang: String,
}
