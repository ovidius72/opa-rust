pub mod rego_types {
    use std::collections::HashMap;

    use crate::opa_compile_response_parser::opa_compile_response_parser::OpaCompilerResponseParser;
    use crate::rego_exp::rego_exp::RegoExp;
    use crate::rego_ref::rego_ref::RegoRef;
    use crate::rego_rule::rego_rule::RegoRule;

    pub enum RegoValue {
        String(String),
        Boolean(bool),
        None,
        Number(i8),
        Any(Vec<String>),
        Record(HashMap<String, String>),
    }

    impl std::fmt::Debug for RegoValue {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{:?}", self)
        }
    }
    impl std::fmt::Display for RegoValue {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{:?}", self)
        }
    }

    impl Clone for RegoValue {
        fn clone(&self) -> Self {
            match self {
                RegoValue::String(s) => RegoValue::String(s.clone()),
                RegoValue::Boolean(b) => RegoValue::Boolean(*b),
                RegoValue::None => RegoValue::None,
                RegoValue::Number(n) => RegoValue::Number(*n),
                RegoValue::Any(v) => RegoValue::Any(v.clone()),
                RegoValue::Record(r) => RegoValue::Record(r.clone()),
            }
        }
    }
    pub struct RegoRefPart {
        kind: String,
        value: String,
    }
    pub struct RegoRuleOption {
        pub name: Option<String>,
        pub full_name: Option<String>,
        pub is_default: Option<bool>,
        pub value: Option<RegoValue>,
        pub expressions: Option<Vec<RegoExp>>,
        pub is_complete_evaluated: Option<bool>,
        pub parser: Option<OpaCompilerResponseParser>,
    }

    pub struct CompleteRuleResult {
        full_name: String,
        name: String,
        value: RegoValue,
        is_complete_evaluated: bool,
        residual_rules: Option<Vec<RegoRule>>,
    }

    pub enum RegoTermValue {
        Ref(RegoRef),
        Value(RegoValue),
    }
    impl Clone for RegoTermValue {
        fn clone(&self) -> Self {
            match self {
                RegoTermValue::Ref(r) => RegoTermValue::Ref(r.clone()),
                RegoTermValue::Value(v) => RegoTermValue::Value(v.clone()),
            }
        }
    }
    fn build() {
        let v = RegoTermValue::Value(RegoValue::String("Ciao".to_string()));
    }
}
