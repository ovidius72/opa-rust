pub mod rego_types {
    use crate::rego_exp::rego_exp::RegoExp;
    use crate::rego_ref::rego_ref::RegoRef;
    use crate::rego_rule::rego_rule::RegoRule;
    use crate::rego_term::rego_term::OpaCompilerResponseParser;

    struct Record {
        key: String,
        value: String,
    }
    impl Clone for Record {
        fn clone(&self) -> Self {
            Record {
                key: self.key.clone(),
                value: self.value.clone(),
            }
        }
    }

    pub enum RegoValue {
        string(String),
        boolean(bool),
        None,
        number(i8),
        any(Vec<String>),
        record(Record),
    }

    impl Clone for RegoValue {
        fn clone(&self) -> Self {
            match self {
                RegoValue::string(s) => RegoValue::string(s.clone()),
                RegoValue::boolean(b) => RegoValue::boolean(*b),
                RegoValue::None => RegoValue::None,
                RegoValue::number(n) => RegoValue::number(*n),
                RegoValue::any(v) => RegoValue::any(v.clone()),
                RegoValue::record(r) => RegoValue::record(r.clone()),
            }
        }
    }
    pub struct RegoRefPart {
        kind: String,
        value: String,
    }
    pub struct RegoRuleOption {
        pub name: Option<String>,
        pub fullName: Option<String>,
        pub isDefault: Option<bool>,
        pub value: Option<RegoValue>,
        pub expressions: Option<Vec<RegoExp>>,
        pub isCompleteEvaluated: Option<bool>,
        pub parser: Option<OpaCompilerResponseParser>,
    }

    pub struct CompleteRuleResult {
        fullName: String,
        name: String,
        value: RegoValue,
        isCompleteEvaluated: bool,
        residualRules: Option<Vec<RegoRule>>,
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
        let v = RegoTermValue::Value(RegoValue::string("Ciao".to_string()));
    }
}
