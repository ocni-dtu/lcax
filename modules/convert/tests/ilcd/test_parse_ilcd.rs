use lcax_convert::ilcd;
use lcax_models::epd::Standard;
use lcax_models::life_cycle_base::ImpactCategoryKey;
use std::fs;
use std::path::Path;

macro_rules! parse_ilcd_a1_tests {
    ($($name:ident: $value:expr)*) => {
    $(
        #[test]
        fn $name() -> Result<(), String> {
            let (file_name, standard) = $value;

            let root_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
            let file_path = root_dir.join("tests/ilcd/datafixtures").join(file_name);
            let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

            match ilcd::parse::parse_ilcd(&contents) {
                Ok(epd) => {
                    // Assert EPD Info
                    assert!(!epd.id.is_empty());
                    assert!(!epd.name.is_empty());
                    if standard == "a1" {
                        assert!(matches!(epd.standard, Standard::EN15804A1));
                    } else {
                        assert!(matches!(epd.standard, Standard::EN15804A2));
                    }

                    // Assert Impact Category Values
                    assert!(!epd.impacts.get(&ImpactCategoryKey::GWP).unwrap().is_empty());
                    assert!(!epd.impacts.get(&ImpactCategoryKey::ODP).unwrap().is_empty());
                    assert!(!epd.impacts.get(&ImpactCategoryKey::AP).unwrap().is_empty());
                    assert!(!epd.impacts.get(&ImpactCategoryKey::POCP).unwrap().is_empty());
                    assert!(!epd.impacts.get(&ImpactCategoryKey::ADPE).unwrap().is_empty());
                    assert!(!epd.impacts.get(&ImpactCategoryKey::ADPF).unwrap().is_empty());

                    if standard == "a2" {
                        assert!(!epd.impacts.get(&ImpactCategoryKey::EP_FW).unwrap().is_empty());
                        assert!(!epd.impacts.get(&ImpactCategoryKey::EP_MAR).unwrap().is_empty());
                        assert!(!epd.impacts.get(&ImpactCategoryKey::EP_TER).unwrap().is_empty());
                        assert!(!epd.impacts.get(&ImpactCategoryKey::GWP_FOS).unwrap().is_empty());
                        assert!(!epd.impacts.get(&ImpactCategoryKey::GWP_BIO).unwrap().is_empty());
                        assert!(!epd.impacts.get(&ImpactCategoryKey::GWP_LUL).unwrap().is_empty());
                        assert!(!epd.impacts.get(&ImpactCategoryKey::PM).unwrap().is_empty());
                        assert!(!epd.impacts.get(&ImpactCategoryKey::WDP).unwrap().is_empty());
                        // assert!(!epd.impacts.get(&ImpactCategoryKey::IRP).unwrap().is_empty());
                        // assert!(!epd.impacts.get(&ImpactCategoryKey::ETP_FW).unwrap().is_empty());
                        // assert!(!epd.impacts.get(&ImpactCategoryKey::HTP_C).unwrap().is_empty());
                        // assert!(!epd.impacts.get(&ImpactCategoryKey::HTP_NC).unwrap().is_empty());
                        // assert!(!epd.impacts.get(&ImpactCategoryKey::SQP).unwrap().is_empty());
                    }

                    Ok(())
                }
                Err(error) => Err(error.to_string())
            }
        }
    )*
    }
}
parse_ilcd_a1_tests! {
    // A1
    ilcd_00c28f1f: ("00c28f1f-1d49-4c81-9208-138922a1dd6c.json", "a1")
    ilcd_0e80e6e7: ("0e80e6e7-6882-47be-8bd8-5cd869a746d9.json", "a1")
    ilcd_f63ac879: ("f63ac879-fa7d-4f91-813e-e816cbdf1927.json", "a1")
    ilcd_0b488798: ("0b488798-140f-4efa-96e2-55aa46ed129a.json", "a1")
    ilcd_0d1e4a59: ("0d1e4a59-4901-4973-a26f-1698f65a780f.json", "a1")
    ilcd_0b4c397d: ("0b4c397d-c7a1-4ceb-9718-184334f6364e.json", "a1")
    ilcd_0e0c4e37: ("0e0c4e37-b7e6-4a4f-b1c9-d36da0aa16f5.json", "a1")
    ilcd_023f3b97: ("023f3b97-976a-41c4-b0f1-5357b9dc5b3e.json", "a1")
    ilcd_c23b2987: ("c23b2987-776d-4d55-91c7-5f2a0f2c50f1.json", "a1")
    // A2
    ilcd_0e9fd868: ("0e9fd868-9656-489e-be6c-8251b3d43283.json", "a2")
    ilcd_0cb92770: ("0cb92770-9007-48c6-bc03-466af8894419.json", "a2")
    ilcd_0aa8b645: ("0aa8b645-02d9-41b4-8aa3-70335af2a9e7.json", "a2")
    ilcd_335241f9: ("335241f9-db84-486c-9a19-cd5ebb791903.json", "a2")
    ilcd_503dfca1: ("503dfca1-7c65-4179-9ffa-ebc6d8b48b7d.json", "a2")
    ilcd_b56530ee: ("b56530ee-77bf-49bd-7997-08d972c43176.json", "a2")
    // New
    ilcd_1bf3e138: ("1bf3e138-54a4-4155-7116-08da598ce856.json", "a2")
    ilcd_881b28b9: ("881b28b9-aaf3-4d80-aea5-08db7e36184f.json", "a2")
    ilcd_459392b1: ("459392b1-18ad-4429-721e-08da598ce856.json", "a2")
    ilcd_e7ff6cf1: ("e7ff6cf1-d493-4cf0-ba82-6b3f1f6f71e7.json", "a1")
    ilcd_f0e092b5: ("f0e092b5-772f-4e0a-e997-08dab10a8a87.json", "a2")
    ilcd_0e43fd10: ("0e43fd10-1ca4-4baa-ae9f-08db7e36184f.json", "a2")

}

#[test]
fn test_parse_ilcd_short() -> Result<(), String> {
    let root_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let file_path = root_dir.join("tests/ilcd/datafixtures/f63ac879_test.json");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    match ilcd::parse::parse_ilcd(&contents) {
        Ok(_) => Err(String::from("Did not fail")),
        Err(_) => Ok(()),
    }
}

#[test]
fn test_ilcd_header_defaults_multi_group_scenarios_and_default_invariant() -> Result<(), String> {
    use lcax_models::life_cycle_base::LifeCycleModule;

    // Tests simultaneous exchangeDirection + 'exchange direction' fields,
    // EF 3.1 UUIDs + unparenthesized labels + primary energy flow UUIDs,
    // and multi-group ILCD+EPD scenario semantics:
    //   1. Non-first default=true scenario S1 after S0
    //   2. Orthogonal multi-group default=true (Packaging_A5 in group 'Modul A5' retained across EoL branches)
    //   3. Active scenario overrides dummy unscoped parent column on C4=0.0 (S1 -> 1.78, S2 explicit null -> None)
    //   4. Feeding-phase additive Module D: unscoped D (-0.04 = D/A5) + EoL scenario D (S1=-0.26 -> -0.30; S2=-0.81 -> -0.85)
    //   5. Strict invariant: parse_ilcd(sample).impacts == parse_ilcd_scenarios(sample)["S1"].impacts
    let sample = r#"{
      "version": "1.1",
      "processInformation": {
        "dataSetInformation": {
          "UUID": "f74de00e-1ef5-4e02-bef5-9bd4f86568bf",
          "name": { "baseName": [{ "lang": "en", "value": "ILCD Multi-Scenario Fixture" }] },
          "other": {
            "anies": [{
              "scenario": [
                { "name": "S0", "group": "EoL" },
                { "name": "S1", "group": "EoL", "default": true },
                { "name": "S2", "group": "EoL", "default": false },
                { "name": "Packaging_A5", "group": "Modul A5", "default": true }
              ]
            }]
          }
        },
        "time": { "referenceYear": 2025, "dataSetValidUntil": 2030 },
        "geography": { "locationOfOperationSupplyOrProduction": { "location": "DEU" } }
      },
      "modellingAndValidation": {
        "complianceDeclarations": {
          "compliance": [{
            "referenceToComplianceSystem": {
              "type": "source data set",
              "shortDescription": [{ "lang": "en", "value": "EN 15804+A2" }]
            }
          }]
        }
      },
      "exchanges": {
        "exchange": [
          {
            "dataSetInternalID": 0,
            "referenceToFlowDataSet": { "type": "flow data set", "shortDescription": [{ "lang": "en", "value": "Product" }] },
            "exchangeDirection": "OUTPUT",
            "exchange direction": "Output",
            "referenceFlow": true,
            "flowProperties": [{ "uuid": "93a60a56-a3c8-11da-a746-0800200b9a66", "meanValue": 1.0, "referenceFlowProperty": true, "referenceUnit": "kg" }]
          },
          {
            "dataSetInternalID": 1,
            "referenceToFlowDataSet": {
              "type": "flow data set",
              "refObjectId": "53f97275-fa8a-4cdd-9024-65936002acd0",
              "shortDescription": [{ "lang": "de", "value": "Total erneuerbare Primaerenergie" }]
            },
            "exchangeDirection": "INPUT",
            "exchange direction": "Input",
            "other": {
              "anies": [
                { "module": "A1-A3", "value": "12.5" },
                { "module": "C3", "scenario": "S0", "value": "0.50" },
                { "module": "C3", "scenario": "S1", "value": "1.25" },
                { "module": "C3", "scenario": "S2", "value": "9.75" }
              ]
            }
          }
        ]
      },
      "LCIAResults": {
        "LCIAResult": [
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "a7ea142a-9749-11ed-a8fc-0242ac120002",
              "shortDescription": [{ "lang": "en", "value": "GWP-total" }]
            },
            "other": {
              "anies": [
                { "module": "A1", "scenario": "S1", "value": "1.00" },
                { "module": "A2", "scenario": "S1", "value": "0.50" },
                { "module": "A3", "scenario": "S1", "value": "1.23" },
                { "module": "A5", "scenario": "Packaging_A5", "value": "0.25" },
                { "module": "C3", "scenario": "S0", "value": "0.99" },
                { "module": "C3", "scenario": "S1" },
                { "module": "C3", "scenario": "S2", "value": "3.60" },
                { "module": "C4", "value": "0.00" },
                { "module": "C4", "scenario": "S0", "value": "0.10" },
                { "module": "C4", "scenario": "S1", "value": "1.78" },
                { "module": "C4", "scenario": "S2" },
                { "module": "D", "value": "-0.04" },
                { "module": "D", "scenario": "S1", "value": "-0.26" },
                { "module": "D", "scenario": "S2", "value": "-0.81" }
              ]
            }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "a7ea186c-9749-11ed-a8fc-0242ac120002",
              "shortDescription": [{ "lang": "en", "value": "GWP-fossil" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "2.71" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "a7ea19c0-9749-11ed-a8fc-0242ac120002",
              "shortDescription": [{ "lang": "en", "value": "GWP-biogenic" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "0.02" }] }
          }
        ]
      }
    }"#;

    let epd = ilcd::parse::parse_ilcd(sample).map_err(|e| e.to_string())?;
    let gwp = epd
        .impacts
        .get(&ImpactCategoryKey::GWP)
        .ok_or("missing GWP")?;
    assert!((gwp.get(&LifeCycleModule::A1A3).unwrap().unwrap() - 2.73).abs() < 1e-12);
    assert_eq!(gwp.get(&LifeCycleModule::A5), Some(&Some(0.25)));
    assert_eq!(gwp.get(&LifeCycleModule::C3), None);
    assert_eq!(gwp.get(&LifeCycleModule::C4), Some(&Some(1.78)));
    assert!((gwp.get(&LifeCycleModule::D).unwrap().unwrap() - (-0.30)).abs() < 1e-12);

    let gwp_fos = epd
        .impacts
        .get(&ImpactCategoryKey::GWP_FOS)
        .ok_or("missing GWP_FOS")?;
    let gwp_bio = epd
        .impacts
        .get(&ImpactCategoryKey::GWP_BIO)
        .ok_or("missing GWP_BIO")?;
    assert_eq!(gwp_fos.get(&LifeCycleModule::A1A3), Some(&Some(2.71)));
    assert_eq!(gwp_bio.get(&LifeCycleModule::A1A3), Some(&Some(0.02)));

    let pert = epd
        .impacts
        .get(&ImpactCategoryKey::PERT)
        .ok_or("missing PERT")?;
    assert_eq!(pert.get(&LifeCycleModule::A1A3), Some(&Some(12.5)));
    assert_eq!(pert.get(&LifeCycleModule::C3), Some(&Some(1.25)));

    let by_scen = ilcd::parse::parse_ilcd_scenarios(sample).map_err(|e| e.to_string())?;
    assert_eq!(by_scen.len(), 4);
    // Strict invariant: default parse equals primary default scenario parse
    assert_eq!(
        serde_json::to_value(&epd.impacts).unwrap(),
        serde_json::to_value(&by_scen.get("S1").unwrap().impacts).unwrap()
    );
    assert_eq!(
        serde_json::to_value(&epd.impacts).unwrap(),
        serde_json::to_value(&by_scen.get("Packaging_A5").unwrap().impacts).unwrap()
    );

    let s2_gwp = by_scen
        .get("S2")
        .unwrap()
        .impacts
        .get(&ImpactCategoryKey::GWP)
        .unwrap();
    assert_eq!(s2_gwp.get(&LifeCycleModule::A5), Some(&Some(0.25)));
    assert_eq!(s2_gwp.get(&LifeCycleModule::C3), Some(&Some(3.60)));
    assert_eq!(s2_gwp.get(&LifeCycleModule::C4), None);
    assert!((s2_gwp.get(&LifeCycleModule::D).unwrap().unwrap() - (-0.85)).abs() < 1e-12);
    Ok(())
}

#[test]
fn test_ef31_jrc_obd_bauepd_canonical_vs_epdnorge_transposed_and_iobc_exclusion(
) -> Result<(), String> {
    use lcax_models::life_cycle_base::LifeCycleModule;

    let jrc_obd = r#"{
      "version": "1.1",
      "processInformation": {
        "dataSetInformation": {
          "UUID": "4f0df91e-dbc6-457b-bdd9-bf6ca0b518d3",
          "name": { "baseName": [{ "lang": "en", "value": "JRC EF 3.1 Canonical Fixture" }] }
        },
        "time": { "referenceYear": 2025, "dataSetValidUntil": 2030 },
        "geography": { "locationOfOperationSupplyOrProduction": { "location": "AUT" } }
      },
      "modellingAndValidation": {
        "complianceDeclarations": {
          "compliance": [{
            "referenceToComplianceSystem": {
              "shortDescription": [{ "lang": "en", "value": "EN 15804+A2" }]
            }
          }]
        }
      },
      "exchanges": { "exchange": [] },
      "LCIAResults": {
        "LCIAResult": [
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "a7ea142a-9749-11ed-a8fc-0242ac120002",
              "shortDescription": [{ "lang": "en", "value": "Climate change" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "-19.49" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "a7ea19c0-9749-11ed-a8fc-0242ac120002",
              "shortDescription": []
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "16.90" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "a7ea186c-9749-11ed-a8fc-0242ac120002",
              "shortDescription": [{ "lang": "en", "value": "Climate change-Biogenic" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "-36.41" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "fb774615-0575-45de-9a89-1ded92f19770",
              "shortDescription": [{ "lang": "en", "value": "Global warming potential except emissions and uptake of biogenic carbon" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "16.92" }] }
          }
        ]
      }
    }"#;

    let epd = ilcd::parse::parse_ilcd(jrc_obd).map_err(|e| e.to_string())?;
    assert_eq!(
        epd.impacts
            .get(&ImpactCategoryKey::GWP)
            .and_then(|c| c.get(&LifeCycleModule::A1A3)),
        Some(&Some(-19.49))
    );
    assert_eq!(
        epd.impacts
            .get(&ImpactCategoryKey::GWP_FOS)
            .and_then(|c| c.get(&LifeCycleModule::A1A3)),
        Some(&Some(16.90))
    );
    assert_eq!(
        epd.impacts
            .get(&ImpactCategoryKey::GWP_BIO)
            .and_then(|c| c.get(&LifeCycleModule::A1A3)),
        Some(&Some(-36.41))
    );
    Ok(())
}

#[test]
fn test_multilingual_conflict_ep_underscore_secondary_flows_and_orthogonal_d() -> Result<(), String>
{
    use lcax_models::life_cycle_base::LifeCycleModule;

    let fixture = r#"{
      "version": "1.1",
      "processInformation": {
        "dataSetInformation": {
          "UUID": "27f20dc1-5529-4194-8a06-1ae5b7ba6a51",
          "name": { "baseName": [{ "lang": "en", "value": "Cross-Registry Edge Case Fixture" }] },
          "other": {
            "anies": [{
              "scenario": [
                { "name": "S1", "group": "EoL", "default": true },
                { "name": "Packaging_A5", "group": "Modul A5", "default": true }
              ]
            }]
          }
        },
        "time": { "referenceYear": 2025, "dataSetValidUntil": 2030 },
        "geography": { "locationOfOperationSupplyOrProduction": { "location": "DEU" } }
      },
      "modellingAndValidation": {
        "complianceDeclarations": {
          "compliance": [{
            "referenceToComplianceSystem": {
              "shortDescription": [{ "lang": "en", "value": "EN 15804+A2" }]
            }
          }]
        }
      },
      "exchanges": {
        "exchange": [
          {
            "dataSetInternalID": 1,
            "referenceToFlowDataSet": {
              "type": "flow data set",
              "refObjectId": "64333088-a55f-4aa2-9a31-c10b07816787",
              "shortDescription": [{ "lang": "en", "value": "Use of renewable secondary fuels (SF)" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "4.50" }] }
          },
          {
            "dataSetInternalID": 2,
            "referenceToFlowDataSet": {
              "type": "flow data set",
              "refObjectId": "3cf952c8-f3a4-461d-8c96-96456ca62246",
              "shortDescription": [{ "lang": "en", "value": "FW" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "0.18" }] }
          }
        ]
      },
      "LCIAResults": {
        "LCIAResult": [
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "b5c611c6-def3-11e6-bf01-fe55135034f3",
              "shortDescription": [
                { "lang": "en", "value": "Acidification potential, Accumulated Exceedance (AP)" },
                { "lang": "de", "value": "Versauerungspotenzial, kumulierte Ueberschreitung (AP)" }
              ]
            },
            "other": {
              "anies": [
                { "module": "A1-A3", "value": "0.7558" },
                { "module": "D", "scenario": "Packaging_A5", "value": "-0.04" },
                { "module": "D", "scenario": "S1", "value": "-0.26" }
              ]
            }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "b5c610fe-def3-11e6-bf01-fe55135034f3",
              "shortDescription": [
                { "lang": "en", "value": "Versauerungspotenzial, kumulierte Ueberschreitung (AP)" },
                { "lang": "de", "value": "Bildungspotenzial fuer troposphaerisches Ozon (POCP)" }
              ]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "0.8766" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "refObjectId": "b53ec18f-7377-4ad3-86eb-cc3f4f276b2b",
              "shortDescription": [{ "lang": "en", "value": "Eutrophication potential - freshwater (EP_freshwater)" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "0.0042" }] }
          }
        ]
      }
    }"#;

    let epd = ilcd::parse::parse_ilcd(fixture).map_err(|e| e.to_string())?;
    let ap = epd
        .impacts
        .get(&ImpactCategoryKey::AP)
        .ok_or("missing AP")?;
    let pocp = epd
        .impacts
        .get(&ImpactCategoryKey::POCP)
        .ok_or("missing POCP")?;
    let ep_fw = epd
        .impacts
        .get(&ImpactCategoryKey::EP_FW)
        .ok_or("missing EP_FW")?;
    let rsf = epd
        .impacts
        .get(&ImpactCategoryKey::RSF)
        .ok_or("missing RSF")?;
    let fw = epd
        .impacts
        .get(&ImpactCategoryKey::FW)
        .ok_or("missing FW")?;

    assert_eq!(ap.get(&LifeCycleModule::A1A3), Some(&Some(0.7558)));
    assert!((ap.get(&LifeCycleModule::D).unwrap().unwrap() - (-0.30)).abs() < 1e-12);
    assert_eq!(pocp.get(&LifeCycleModule::A1A3), Some(&Some(0.8766)));
    assert_eq!(ep_fw.get(&LifeCycleModule::A1A3), Some(&Some(0.0042)));
    assert_eq!(rsf.get(&LifeCycleModule::A1A3), Some(&Some(4.50)));
    assert_eq!(fw.get(&LifeCycleModule::A1A3), Some(&Some(0.18)));
    Ok(())
}

#[test]
fn test_bilingual_german_gwp_iobc_never_overwrites_core_gwp_total() -> Result<(), String> {
    let payload = r#"{
      "processInformation": {
        "dataSetInformation": {
          "UUID": "00000000-0000-4000-8000-000000000501",
          "name": { "baseName": [{ "lang": "en", "value": "Bilingual DE+EN GWP-IOBC Exclusion Fixture" }] }
        },
        "time": { "referenceYear": 2025, "dataSetValidUntil": 2030 }
      },
      "modellingAndValidation": {
        "LCIMethodAndAllocation": { "typeOfDataSet": "EPD" },
        "complianceDeclarations": { "compliance": [] }
      },
      "administrativeInformation": {
        "dataEntryBy": { "timeStamp": "2025-01-01T00:00:00Z" },
        "publicationAndOwnership": { "dataSetVersion": "01.00.000" }
      },
      "exchanges": {
        "exchange": [
          {
            "dataSetInternalID": 0,
            "referenceToFlowDataSet": {
              "type": "flow data set",
              "refObjectId": "d7fe48a5-0000-0000-0000-000000000000",
              "shortDescription": [{ "lang": "en", "value": "Materials for recycling  (MFR" }]
            },
            "meanAmount": 1.0,
            "other": { "anies": [{ "module": "C3", "value": "12.5" }] }
          }
        ]
      },
      "LCIAResults": {
        "LCIAResult": [
          {
            "referenceToLCIAMethodDataSet": {
              "type": "LCIA method data set",
              "refObjectId": "6a37f984-a4b3-458a-a20a-64418c145fa2",
              "shortDescription": [
                { "lang": "de", "value": "Globales Erwaermungspotenzial - total (GWP-total)" },
                { "lang": "en", "value": "Climate change" }
              ]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "10.5" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "type": "LCIA method data set",
              "refObjectId": "fb774615-0575-45de-9a89-1ded92f19770",
              "shortDescription": [
                { "lang": "de", "value": "Globales Erwaermungspotenzial (GWP) - ausser Emissionen und Aufnahme von biogenem Kohlenstoff" },
                { "lang": "en", "value": "Global warming potential (GWP-IOBC) - except emissions and uptake of biogenic carbon" }
              ]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "999.99" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "type": "LCIA method data set",
              "refObjectId": "00000000-0000-0000-0000-000000000099",
              "shortDescription": [{ "lang": "en", "value": "EP" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "0.42" }] }
          }
        ]
      }
    }"#;

    use lcax_models::life_cycle_base::LifeCycleModule;
    let epd = ilcd::parse::parse_ilcd(payload).map_err(|e| e.to_string())?;
    let impacts = epd.impacts;
    assert_eq!(
        impacts
            .get(&ImpactCategoryKey::GWP)
            .and_then(|m| m.get(&LifeCycleModule::A1A3))
            .copied()
            .flatten(),
        Some(10.5)
    );
    assert_eq!(
        impacts
            .get(&ImpactCategoryKey::MRF)
            .and_then(|m| m.get(&LifeCycleModule::C3))
            .copied()
            .flatten(),
        Some(12.5)
    );
    assert_eq!(
        impacts
            .get(&ImpactCategoryKey::EP)
            .and_then(|m| m.get(&LifeCycleModule::A1A3))
            .copied()
            .flatten(),
        Some(0.42)
    );
    Ok(())
}

#[test]
fn test_nonfinite_sentinels_partial_group_defaults_duplicate_merge_and_unparen_iobc(
) -> Result<(), String> {
    use lcax_models::life_cycle_base::LifeCycleModule;

    let payload = r#"{
      "processInformation": {
        "dataSetInformation": {
          "UUID": "00000000-0000-4000-8000-000000000601",
          "name": { "baseName": [{ "lang": "en", "value": "Boundary Invariants Fixture" }] },
          "other": {
            "anies": [{
              "scenario": [
                { "name": "EoL_1", "group": "EoL" },
                { "name": "EoL_2", "group": "EoL" },
                { "name": "Pkg_1", "default": true, "group": "Packaging" }
              ]
            }]
          }
        },
        "time": { "referenceYear": 2025, "dataSetValidUntil": 2030 }
      },
      "modellingAndValidation": {
        "LCIMethodAndAllocation": { "typeOfDataSet": "EPD" },
        "complianceDeclarations": { "compliance": [] }
      },
      "exchanges": {
        "exchange": [
          {
            "dataSetInternalID": 1,
            "referenceToFlowDataSet": {
              "type": "flow data set",
              "refObjectId": "3cf952c8-f3a4-461d-8c96-96456ca62246",
              "shortDescription": [{ "lang": "en", "value": "Use of net fresh water (FW)" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "0.45" }] }
          },
          {
            "dataSetInternalID": 2,
            "referenceToFlowDataSet": {
              "type": "flow data set",
              "refObjectId": "3cf952c8-f3a4-461d-8c96-96456ca62246",
              "shortDescription": [{ "lang": "en", "value": "Use of net fresh water (FW)" }]
            },
            "other": { "anies": [{ "name": "comment", "value": "auxiliary flow metadata" }] }
          }
        ]
      },
      "LCIAResults": {
        "LCIAResult": [
          {
            "referenceToLCIAMethodDataSet": {
              "type": "LCIA method data set",
              "refObjectId": "6a37f984-a4b3-458a-a20a-64418c145fa2",
              "shortDescription": [{ "lang": "en", "value": "Climate change - total (GWP-total)" }]
            },
            "other": {
              "anies": [
                { "module": "A1", "value": "NaN" },
                { "module": "A2", "value": "10.0" },
                { "module": "A5", "scenario": "Pkg_1", "value": "1.2" },
                { "module": "C3", "scenario": "EoL_1", "value": "3.4" },
                { "module": "C3", "scenario": "EoL_2", "value": "5.6" },
                { "module": "C4", "value": "inf" },
                { "module": "D", "value": "-2.0" },
                { "module": "D", "scenario": "EoL_1", "value": "NaN" }
              ]
            }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "type": "LCIA method data set",
              "refObjectId": "11111111-2222-3333-4444-555555555555",
              "shortDescription": [{ "lang": "en", "value": "Climate change - total, GWP-IOBC" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "999.0" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "type": "LCIA method data set",
              "refObjectId": "b5c611c6-def3-11e6-bf01-fe55135034f3",
              "shortDescription": [{ "lang": "en", "value": "Acidification (AP)" }]
            },
            "other": { "anies": [{ "module": "A1-A3", "value": "0.12" }] }
          },
          {
            "referenceToLCIAMethodDataSet": {
              "type": "LCIA method data set",
              "refObjectId": "b4274add-93b7-4905-a5e4-2e878c4e4216",
              "shortDescription": [{ "lang": "en", "value": "Acidification potential (AP)" }]
            },
            "other": {
              "anies": [
                { "module": "A1-A3", "value": "99.0" },
                { "module": "D", "value": "-0.03" }
              ]
            }
          }
        ]
      }
    }"#;

    let epd = ilcd::parse::parse_ilcd(payload).map_err(|e| e.to_string())?;
    let scens = ilcd::parse::parse_ilcd_scenarios(payload).map_err(|e| e.to_string())?;

    let gwp = epd
        .impacts
        .get(&ImpactCategoryKey::GWP)
        .ok_or("missing GWP")?;
    assert_eq!(gwp.get(&LifeCycleModule::A1A3), Some(&Some(10.0)));
    assert_eq!(gwp.get(&LifeCycleModule::A5), Some(&Some(1.2)));
    assert_eq!(gwp.get(&LifeCycleModule::C3), Some(&Some(3.4)));
    assert_eq!(gwp.get(&LifeCycleModule::C4), None);
    assert_eq!(gwp.get(&LifeCycleModule::D), Some(&Some(-2.0)));

    let fw = epd
        .impacts
        .get(&ImpactCategoryKey::FW)
        .ok_or("missing FW")?;
    assert_eq!(fw.get(&LifeCycleModule::A1A3), Some(&Some(0.45)));

    let ap = epd
        .impacts
        .get(&ImpactCategoryKey::AP)
        .ok_or("missing AP")?;
    assert_eq!(ap.get(&LifeCycleModule::A1A3), Some(&Some(0.12)));
    assert_eq!(ap.get(&LifeCycleModule::D), Some(&Some(-0.03)));

    assert_eq!(
        serde_json::to_value(&epd).unwrap(),
        serde_json::to_value(scens.get("EoL_1").unwrap()).unwrap()
    );
    assert_eq!(
        serde_json::to_value(&epd).unwrap(),
        serde_json::to_value(scens.get("Pkg_1").unwrap()).unwrap()
    );
    assert_eq!(
        scens["EoL_2"]
            .impacts
            .get(&ImpactCategoryKey::GWP)
            .and_then(|c| c.get(&LifeCycleModule::C3)),
        Some(&Some(5.6))
    );
    Ok(())
}
