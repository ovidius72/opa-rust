pub mod term {
    pub struct RegoTerm {
        kind: String,
        raw_kind: String,
        // value: RegoTermValue,
        // parser: OpaCompilerResponseParser,
    }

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
}
