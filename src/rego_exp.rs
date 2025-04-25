pub mod rego_exp {
    use crate::{
        rego_term::rego_term::{OpaCompilerResponseParser, RegoTerm},
        rego_types::rego_types::RegoValue,
    };

    pub struct RegoExp {
        terms: Vec<RegoTerm>,
        isNegated: bool,
        isCompleteEvaluated: bool,
        value: RegoValue,
        parser: OpaCompilerResponseParser,
    }

    impl Clone for RegoExp {
        fn clone(&self) -> RegoExp {
            RegoExp {
                terms: self.terms.clone(),
                isNegated: self.isNegated,
                isCompleteEvaluated: self.isCompleteEvaluated,
                value: self.value.clone(),
                parser: self.parser.clone(),
            }
        }
    }

    impl RegoExp {
        pub fn parse_from_data(expData: String, parser: OpaCompilerResponseParser) -> RegoExp {}
        fn evaluate(&self) -> RegoExp {
            if self.terms.is_empty() {
                self.isCompleteEvaluated = true;
                self.value = RegoValue::boolean(!self.isNegated);
                self.isNegated = false;
            }
            if self.terms.len() == 1 {
                let term = self.terms.get(0);
                let value = term.getValue();
            }
        }
        fn term_as_string(&self) {}
    }
}
