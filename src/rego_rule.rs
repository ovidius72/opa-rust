pub mod rego_rule {
    use crate::{
        rego_exp::rego_exp::RegoExp,
        rego_term::rego_term::OpaCompilerResponseParser,
        rego_types::rego_types::{RegoRuleOption, RegoValue},
    };

    pub struct RegoRule {
        name: String,
        fullName: String,
        isDefault: bool,
        value: RegoValue,
        expressions: Vec<RegoExp>,
        isMatched: bool,
        isCompleteEvaluated: bool,
        parser: OpaCompilerResponseParser,
    }
    impl Clone for RegoRule {
        fn clone(&self) -> Self {
            RegoRule {
                name: self.name.clone(),
                fullName: self.fullName.clone(),
                isDefault: self.isDefault,
                value: self.value.clone(),
                expressions: self.expressions.clone(),
                isMatched: self.isMatched,
                isCompleteEvaluated: self.isCompleteEvaluated,
                parser: self.parser.clone(),
            }
        }
    }

    impl RegoRule {
        pub fn new(options: RegoRuleOption) -> RegoRule {
            if options.name.is_none() {
                panic!("Rule name cannot be null")
            }
            if options.fullName.is_none() {
                panic!("Rule full name cannot be null")
            }
            if options.parser.is_none() {
                panic!("Parser cannot be undefined.")
            }
            return RegoRule {
                isCompleteEvaluated: false,
                name: options.name.unwrap_or_else(|| "".to_string()),
                fullName: options.fullName.unwrap_or_else(|| "".to_string()),
                isDefault: options.isDefault.unwrap_or_else(|| false),
                value: options.value.unwrap_or_else(|| RegoValue::boolean(true)),
                expressions: options.expressions.unwrap_or_else(|| Vec::new()),
                isMatched: false,
                parser: options.parser.unwrap(),
            };
        }

        pub fn evaluate(&self) {
          self.expressions = self.expressions.iter().map(|el| -> el.evaluate())
        }
    }
}
