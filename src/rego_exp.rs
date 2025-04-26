pub mod rego_exp {
    use crate::{
        rego_term::rego_term::{OpaCompilerResponseParser, RegoTerm},
        rego_types::rego_types::RegoValue,
        rego_utils::rego_utils::{ExpressionData, ExpressionDataTermEnum},
    };

    pub struct RegoExp {
        terms: Vec<RegoTerm>,
        is_negated: bool,
        is_complete_evaluated: bool,
        value: RegoValue,
        parser: OpaCompilerResponseParser,
    }

    impl Clone for RegoExp {
        fn clone(&self) -> RegoExp {
            RegoExp {
                terms: self.terms.clone(),
                is_negated: self.is_negated,
                is_complete_evaluated: self.is_complete_evaluated,
                value: self.value.clone(),
                parser: self.parser.clone(),
            }
        }
    }

    impl RegoExp {
        pub fn parse_from_data(
            exp_data: ExpressionData,
            parser: OpaCompilerResponseParser,
        ) -> RegoExp {
            let is_negated = exp_data.negated;
            let term_data: Vec<RegoTerm> = vec![];

            match exp_data.terms {
                ExpressionDataTermEnum::Single(t) => {
                    term_data.push(t);
                }
                ExpressionDataTermEnum::List(l) => {
                    if l.is_empty() {
                        if is_negated {
                            panic!("Invalid empty term")
                        }
                        return RegoExp {
                            terms: [],
                            is_negated,
                            is_complete_evaluated: false,
                            value: RegoValue::None,
                            parser,
                        };
                    }
                    term_data = l;
                }
                _ => {
                    panic!("Invalid term falling back to default unimplemented [RegoExpr parse_from_data]");
                }
            }
            let terms = term_data
                .iter()
                .map(|t| RegoTerm::parse_from_data(t, parser));
        }

        fn evaluate(&self) -> RegoExp {
            if self.terms.is_empty() {
                self.is_complete_evaluated = true;
                self.value = RegoValue::boolean(!self.is_negated);
                self.is_negated = false;
            }
            if self.terms.len() == 1 {
                let term = self.terms.get(0);
                let value = term.getValue();
            }
        }
        fn term_as_string(&self) {}
    }
}
