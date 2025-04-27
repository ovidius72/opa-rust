pub mod opa_compile_response_parser {
    use std::collections::HashMap;

    use crate::rego_rule::rego_rule::RegoRule;
    use crate::rego_types::rego_types::{CompleteRuleResult, RegoValue};

    pub struct OpaCompilerResponseParser {
        has_warns: bool,
        warns: Vec<String>,
        complete_rules: Vec<RegoRule>,
        rules: Vec<RegoRule>,
        pub complete_rules_results: HashMap<String, CompleteRuleResult>,
        data: HashMap<String, String>, // this should be a json data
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

        pub fn parse(&self, json_data: String) -> Result<Vec<RegoRule>, String> {
            todo!("To be implemented")
        }
    }
}
