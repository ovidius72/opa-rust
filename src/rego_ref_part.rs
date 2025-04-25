pub mod rego_ref_part {
    use crate::rego_term::rego_term::RegoTermKind;

    #[derive(Debug)]
    pub struct RegoRefPart {
        pub kind: RegoTermKind,
        pub value: String,
    }
    impl Clone for RegoRefPart {
        fn clone(&self) -> Self {
            RegoRefPart {
                kind: self.kind.clone(),
                value: self.value.clone(),
            }
        }
    }
}
