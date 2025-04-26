pub mod opa_compile_response_parser {
    use std::collections::HashMap;

    use crate::rego_rule::rego_rule::RegoRule;
    use crate::rego_types::rego_types::CompleteRuleResult;

    pub struct OpaCompilerResponseParser {
        has_warns: bool,
        warns: Vec<String>,
        complete_rules: Vec<RegoRule>,
        rules: Vec<RegoRule>,
        complete_rules_results: HashMap<String, CompleteRuleResult>,
        data: HashMap<String, String>, // this should be a json data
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

        pub fn evaluate_rule(&self, full_name: String) {
            let rules = self
                .rules
                .iter()
                .filter(|rule| rule.full_name == full_name)
                .collect();
        }
    }
}
