pub mod rego_term {
    use crate::{
        rego_ref::rego_ref::RegoRef,
        rego_types::rego_types::{RegoTermValue, RegoValue},
    };

    // TODO: TO BE DONE
    pub struct OpaCompilerResponseParser {
        value: String,
    }
    impl Clone for OpaCompilerResponseParser {
        fn clone(&self) -> Self {
            OpaCompilerResponseParser {
                value: self.value.clone(),
            }
        }
    }

    pub struct RegoTerm {
        kind: String,
        raw_kind: String,
        value: RegoTermValue,
        parser: OpaCompilerResponseParser,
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

    impl RegoTerm {
        pub fn from(
            kind: String,
            value: RegoTermValue,
            parser: OpaCompilerResponseParser,
            raw_kind: String,
        ) -> RegoTerm {
            RegoTerm {
                kind: kind,
                raw_kind: raw_kind,
                parser: parser,
                value: value,
            }
        }

        pub fn is_ref(&self) -> bool {
            match (self.value) {
                RegoTermValue::Ref(_) => true,
                _ => false,
            }
        }
        pub fn get_ref(self) -> RegoRef {
            if (self.is_ref()) {
                return RegoRef::new(self.value);
            }
        }
        pub fn getValue(&self) -> RegoValue {
            let is_ref = self.is_ref();
        }
        // pub fn parse_from_data(data: RegoTermKind) -> RegoTerm {
        //     if (data == RegoTermKind::Ref) {
        //         let r = RegoRef::parse_from_data(data);
        //         return RegoTerm::from(data);
        //     }
        // }
    }
}
