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
        Array(Vec<Box<RegoValue>>),
        Record(HashMap<String, String>),
        Object(HashMap<String, Box<RegoValue>>),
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
                RegoValue::Object(o) => RegoValue::Object(o.clone()),
                RegoValue::Array(a) => RegoValue::Array(a.clone()),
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
        pub full_name: String,
        pub name: String,
        pub value: RegoValue,
        pub is_complete_evaluated: bool,
        pub residual_rules: Option<Vec<RegoRule>>,
    }

    impl Clone for CompleteRuleResult {
        fn clone(&self) -> Self {
            CompleteRuleResult {
                full_name: self.full_name.clone(),
                name: self.name.clone(),
                value: self.value.clone(),
                is_complete_evaluated: self.is_complete_evaluated,
                residual_rules: self.residual_rules.clone(),
            }
        }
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
