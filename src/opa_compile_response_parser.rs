pub mod opa_compile_response_parser {

    use serde::{Deserialize, Serialize};
    use serde_json::json;
    use std::collections::HashMap;

    use crate::rego_rule::rego_rule::RegoRule;
    use crate::rego_types::rego_types::{CompleteRuleResult, RegoValue};

    // Internal structures for JSON serialization
    #[derive(Serialize, Deserialize)]
    struct Path {
        #[serde(rename = "type")]
        r#type: String,
        value: String,
    }

    type Term = Path;

    #[derive(Serialize, Deserialize)]
    struct Package {
        path: Vec<Path>,
    }

    #[derive(Serialize, Deserialize)]
    struct Head {
        name: String,
        value: Path,
    }

    #[derive(Serialize, Deserialize)]
    struct Body {
        index: i16,
        terms: Vec<Term>,
    }
    // <- JSON Structs

    pub enum ParserDataType {
        Json(serde_json::Value),
        String(String),
    }
    pub enum OpaCompilerData {
        Json(String),
        String(String),
    }
    pub struct OpaCompilerResponseParser {
        pub has_warns: bool,
        pub warns: Vec<String>,
        pub complete_rules: Vec<RegoRule>,
        pub rules: Vec<RegoRule>,
        pub complete_rules_results: HashMap<String, CompleteRuleResult>,
        pub data: HashMap<String, String>, // this should be a json data
    }

    impl Clone for OpaCompilerResponseParser {
        fn clone(&self) -> Self {
            OpaCompilerResponseParser {
                has_warns: self.has_warns,
                warns: self.warns.clone(),
                complete_rules: self.complete_rules.clone(),
                rules: self.rules.clone(),
                complete_rules_results: self.complete_rules_results.clone(),
                data: self.data.clone(),
            }
        }
    }

    impl OpaCompilerResponseParser {
        pub fn new() -> OpaCompilerResponseParser {
            OpaCompilerResponseParser {
                has_warns: false,
                warns: vec![],
                complete_rules: vec![],
                rules: vec![],
                complete_rules_results: HashMap::new(),
                data: HashMap::new(),
            }
        }

        pub fn evaluate_rule(&self, full_name: String) -> Option<CompleteRuleResult> {
            let rules = self
                .rules
                .iter()
                .clone()
                .filter(|rule| rule.full_name == full_name)
                .collect::<Vec<&RegoRule>>();

            if rules.len() > 0 {
                return None;
            }

            let default_rule = rules.iter().find(|rule| rule.is_default);
            let default_value = match default_rule {
                Some(d) => d.value.clone().to_string(),
                _ => "".to_string(),
            };

            let rules = rules
                .iter()
                .copied()
                .filter(|rule| {
                    !rule.is_default && (!rule.is_complete_evaluated && !rule.is_matched)
                })
                .collect::<Vec<&RegoRule>>();

            if rules.len() == 0 {
                return Some(CompleteRuleResult {
                    full_name,
                    name: match default_rule {
                        None => "".to_string(),
                        _ => default_rule.unwrap().name.clone(),
                    },
                    value: RegoValue::String(default_value),
                    is_complete_evaluated: true,
                    residual_rules: Some(Vec::<RegoRule>::new()),
                });
            }

            return Some(CompleteRuleResult {
                full_name,
                name: match default_rule {
                    None => "".to_string(),
                    _ => default_rule.unwrap().name.clone(),
                },
                value: RegoValue::String(default_value),
                is_complete_evaluated: false,
                residual_rules: Some(rules.iter().copied().map(|r| r.clone()).collect()),
            });
        }

        pub fn parse(&self, data: ParserDataType) -> Result<Vec<RegoRule>, String> {
            let json_result: serde_json::Value;
            match data {
                ParserDataType::Json(json) => json_result = json,
                ParserDataType::String(s) => {
                    let result = match serde_json::from_str(&s) {
                        Ok(res) => json_result = res,
                        Err(e) => return Err("Error parsing string to json".to_string()),
                    };
                }
            }
            let data = &json_result["result"];
            if data.as_str().is_none() {
                return Ok(vec![]);
            }

            let support = json_result["result"]["support"].as_array();
            let queries = json_result["result"]["queries"].as_array();

            let packages = support.unwrap_or(&vec![]);
            let queries = queries.unwrap_or(&vec![]);

            let default_query_package = json!({
              "package": {
                "path": [Path { r#type: "var".to_string(), value: "query".to_string()}]
              },
              "rules": [],
            });

            let default_rule_body = queries
                .iter()
                .filter_map(|f| {
                    if !f.is_null() {
                        return Some(f);
                    }
                    return None;
                })
                .collect();

            let default_rule = json!({
              "head": {
                "name": "default",
                "value": {
                  "type": "boolean",
                  "value": true
                }
              },
              "body": default_rule_body
            });

            let default_query_packages = r#"
              "package": {
                "path": [
                  {
                    "type": "var",
                    "value": "query"
                  }
                ]
              },
              "rules": []
              "#;

            return Ok(vec![]);
        }
    }
}
