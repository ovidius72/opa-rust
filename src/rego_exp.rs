pub mod rego_exp {
    use crate::{
        opa_compile_response_parser::opa_compile_response_parser::OpaCompilerResponseParser,
        rego_term::rego_term::RegoTerm,
        rego_types::rego_types::{RegoTermValue, RegoValue},
        rego_utils::rego_utils::{ExpressionData, ExpressionDataTermEnum},
    };

    pub struct RegoExp {
        pub terms: Vec<RegoTerm>,
        pub is_negated: bool,
        pub is_complete_evaluated: bool,
        pub value: RegoValue,
        pub parser: OpaCompilerResponseParser,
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
        ) -> Result<RegoExp, String> {
            let is_negated = exp_data.negated;
            let mut term_data: Vec<RegoTerm> = vec![];

            match exp_data.terms {
                ExpressionDataTermEnum::Single(t) => {
                    term_data.push(t);
                }
                ExpressionDataTermEnum::List(l) => {
                    if l.is_empty() {
                        if is_negated {
                            panic!("Invalid empty term")
                        }
                        return Ok(RegoExp {
                            terms: vec![],
                            is_negated,
                            is_complete_evaluated: false,
                            value: RegoValue::None,
                            parser,
                        });
                    }
                    term_data = l;
                }
                _ => {
                    panic!(
                        "Invalid term falling back to default unimplemented [RegoExpr parse_from_data]"
                    );
                }
            }
            let terms: Vec<RegoTerm> = term_data
                .iter()
                .map(|t| RegoTerm::parse_from_data(t.clone(), parser.clone()).unwrap())
                .collect();

            let exp = RegoExp {
                terms,
                is_negated,
                is_complete_evaluated: false,
                value: RegoValue::None,
                parser,
            };
            exp.evaluate();
            Ok(exp)
        }

        pub fn evaluate(&mut self) -> Result<RegoExp, String> {
            match self.terms.len() {
                0 => {
                    self.is_complete_evaluated = true;
                    self.value = RegoValue::Boolean(!self.is_negated);
                    self.is_negated = false;
                }
                1 => {
                    let term = self.terms.get(0).unwrap();
                    let value = term.get_value();
                    match value {
                        Some(v) => {
                            self.is_complete_evaluated = true;
                            self.value = v;
                            self.is_negated = false;
                            return Ok(self.clone());
                        }
                        None => return Ok(self.clone()),
                    }
                }
                3 => {
                    let (operator, operands) = self.to_operator_operands_vec();
                    let idx = operands.iter().position(|i| i.is_ref());
                    if !idx.is_some() {
                        return Ok(self.clone());
                    } else {
                        let operands_values = operands
                            .iter()
                            .map(|op| op.get_value().unwrap())
                            .collect::<Vec<&RegoTerm>>();

                        let left_operand = operands_values.get(0).unwrap_or_default("".to_string());
                        let right_operand =
                            operands_values.get(1).unwrap_or_default("".to_string());
                        let value = false;
                        match operator.as_str() {
                            "=" => value = left_operand == right_operand,
                            "!=" => value = left_operand != right_operand,
                            ">" => value = left_operand > right_operand,
                            ">=" => value = left_operand >= right_operand,
                            "<" => value = left_operand < right_operand,
                            "<=" => value = left_operand <= right_operand,
                            _ => {
                                return Err(
                                    "Invalid rego expression. unknown number of terms".to_string()
                                );
                            }
                        }
                        self.is_complete_evaluated = true;
                        self.value = RegoValue::Boolean(value);
                        return Ok(self.clone());
                    }
                }
                _ => {
                    return Err("Invalid rego expression. unknown number of terms".to_string());
                }
            }
            Ok(self.clone())
        }
        fn to_operator_operands_vec(&self) -> (String, Vec<RegoTerm>) {
            if self.terms.len() != 3 {
                panic!("Invalid rego expression. unknown number of terms");
            }
            let operands: Vec<RegoTerm> = vec![];
            let operator = None;
            self.terms.iter().for_each(|term| {
                let is_operator = term.is_operator();
                if is_operator {
                    operator = term.as_operator();
                } else {
                    let value = term.get_value();
                    let raw_kind = term.kind;
                    match value {
                        Some(v) => {
                            operands.push(RegoTerm {
                                kind: raw_kind,
                                value: RegoTermValue::Value(v),
                                parser: self.parser.clone(),
                                raw_kind,
                            });
                        }
                        None => operands.push(*term),
                    }
                }
            });
            if operator.is_none() {
                panic!("Invalid rego expression. unknown number of terms");
            }

            if operands.len() != 2 {
                panic!("Invalid rego expression. unknown number of terms");
            }
            (operator.unwrap(), operands)
        }
        fn term_as_string(&self) {}
    }
}
