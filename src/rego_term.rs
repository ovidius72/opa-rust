pub mod rego_term {
    use crate::{
        opa_compile_response_parser::opa_compile_response_parser::OpaCompilerResponseParser,
        rego_ref::rego_ref::RegoRef,
        rego_types::rego_types::{RegoTermValue, RegoValue},
    };

    // TODO: TO BE DONE
    // pub struct OpaCompilerResponseParser {
    //     value: String,
    // }
    // impl Clone for OpaCompilerResponseParser {
    //     fn clone(&self) -> Self {
    //         OpaCompilerResponseParser {
    //             value: self.value.clone(),
    //         }
    //     }
    // }

    pub struct RegoTerm {
        pub kind: String,
        pub raw_kind: String,
        pub value: RegoTermValue,
        pub parser: OpaCompilerResponseParser,
    }

    impl Clone for RegoTerm {
        fn clone(&self) -> Self {
            RegoTerm {
                kind: self.kind.clone(),
                raw_kind: self.raw_kind.clone(),
                value: self.value.clone(),
                parser: self.parser.clone(),
            }
        }
    }

    #[derive(Debug)]
    pub enum RegoTermKind {
        Ref,
        Var,
    }

    impl Clone for RegoTermKind {
        fn clone(&self) -> Self {
            match self {
                RegoTermKind::Ref => RegoTermKind::Ref,
                RegoTermKind::Var => RegoTermKind::Var,
            }
        }
    }

    impl PartialEq for RegoTermKind {
        fn eq(&self, other: &Self) -> bool {
            match (self, other) {
                (RegoTermKind::Ref, RegoTermKind::Ref) => true,
                (RegoTermKind::Var, RegoTermKind::Var) => true,
                _ => false,
            }
        }
    }

    // IMPLEMENTATION
    impl RegoTerm {
        pub fn from(
            kind: String,
            value: RegoTermValue,
            parser: OpaCompilerResponseParser,
            raw_kind: String,
        ) -> RegoTerm {
            RegoTerm {
                kind,
                raw_kind,
                parser,
                value,
            }
        }

        pub fn parse_from_data(
            data: RegoTerm,
            parser: OpaCompilerResponseParser,
        ) -> Result<RegoTerm, String> {
            if data.kind.to_string() == "ref" {
                // Todo: This should be the value of the next return
                // let r = RegoRef::parse_from_data(data.value);
                return Ok(RegoTerm {
                    kind: data.kind,
                    value: data.value,
                    parser,
                    raw_kind: data.raw_kind,
                });
            } else if data.kind.to_string() == "var" {
                Ok(RegoTerm {
                    kind: data.kind,
                    value: data.value,
                    parser,
                    ..data
                })
            } else {
                panic!("Error")
            }
        }

        pub fn as_string(&self) -> String {
            match &self.value {
                RegoTermValue::Ref(r) => r.full_ref_string(None),
                RegoTermValue::Value(v) => v.to_string(),
            }
        }

        pub fn is_ref(&self) -> bool {
            match self.value {
                RegoTermValue::Ref(_) => true,
                _ => false,
            }
        }

        pub fn get_ref(self) -> RegoRef {
            match self.value {
                RegoTermValue::Ref(r) => {
                    return r;
                }
                _ => panic!("Term {} is not a ref", self.raw_kind),
            }
        }

        pub fn has_collection_lookup(&self) -> bool {
            match &self.value {
                RegoTermValue::Ref(r) => r.has_collection_lookup(),
                _ => false,
            }
        }

        pub fn is_simple_collection_lookup(&self) -> bool {
            match &self.value {
                RegoTermValue::Ref(r) => r.is_simple_collection_lookup(),
                _ => false,
            }
        }

        pub fn is_resolve_as_collection_value(&self) -> bool {
            match &self.value {
                RegoTermValue::Ref(r) => r.is_resolve_as_collection_value(),
                _ => false,
            }
        }

        pub fn full_ref_string(&self) -> String {
            match &self.value {
                RegoTermValue::Ref(r) => r.full_ref_string(None),
                _ => panic!("Tried to call `full_ref_string` on a non ref term"),
            }
        }

        pub fn ref_string(&self, removal_prefix: Option<Vec<String>>) -> String {
            match &self.value {
                RegoTermValue::Ref(r) => r.ref_string(removal_prefix),
                _ => panic!("Tried to call `refString` on a non ref term"),
            }
        }

        pub fn as_operator(&self) -> Option<String> {
            match &self.value {
                RegoTermValue::Ref(r) => r.as_operator(),
                _ => panic!("Tried to call `as_operator` on a non ref term"),
            }
        }

        pub fn is_operator(&self) -> bool {
            match &self.value {
                RegoTermValue::Ref(r) => r.is_operator(),
                _ => false,
            }
        }

        pub fn get_value(&self) -> Option<RegoValue> {
            let is_ref = self.is_ref();
            if !is_ref {
                match &self.value {
                    RegoTermValue::Value(v) => return Some(v.clone()),
                    _ => return None,
                }
            } else {
                let is_operator = self.is_operator();
                if is_operator {
                    return None;
                } else {
                    let full_name = self.full_ref_string();
                    let result = self.parser.complete_rules_results.get(&full_name);
                    match result {
                        Some(r) => return Some(r.value.clone()),
                        None => return None,
                    }
                }
            }
        }
    }
}
