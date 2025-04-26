pub mod rego_rule {
    use crate::{
        rego_exp::rego_exp::RegoExp,
        rego_term::rego_term::OpaCompilerResponseParser,
        rego_types::rego_types::{RegoRuleOption, RegoValue},
    };

    pub struct RegoRule {
        name: String,
        full_name: String,
        is_default: bool,
        value: RegoValue,
        expressions: Vec<RegoExp>,
        is_matched: bool,
        is_complete_evaluated: bool,
        parser: OpaCompilerResponseParser,
    }
    impl Clone for RegoRule {
        fn clone(&self) -> Self {
            RegoRule {
                name: self.name.clone(),
                full_name: self.full_name.clone(),
                is_default: self.is_default,
                value: self.value.clone(),
                expressions: self.expressions.clone(),
                is_matched: self.is_matched,
                is_complete_evaluated: self.is_complete_evaluated,
                parser: self.parser.clone(),
            }
        }
    }

    impl RegoRule {
        pub fn new(options: RegoRuleOption) -> RegoRule {
            if options.name.is_none() {
                panic!("Rule name cannot be null")
            }
            if options.full_name.is_none() {
                panic!("Rule full name cannot be null")
            }
            if options.parser.is_none() {
                panic!("Parser cannot be undefined.")
            }
            return RegoRule {
                is_complete_evaluated: false,
                name: options.name.unwrap_or_else(|| "".to_string()),
                full_name: options.full_name.unwrap_or_else(|| "".to_string()),
                is_default: options.is_default.unwrap_or_else(|| false),
                value: options.value.unwrap_or_else(|| RegoValue::Boolean(true)),
                expressions: options.expressions.unwrap_or_else(|| Vec::new()),
                is_matched: false,
                parser: options.parser.unwrap(),
            };
        }

        pub fn evaluate(&self) {
          self.expressions = self.expressions.iter().map(|el| -> el.evaluate())
        }
    }
}
