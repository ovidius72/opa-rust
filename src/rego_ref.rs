pub mod rego_ref {
    use crate::{rego_ref_part::rego_ref_part::RegoRefPart, rego_term::rego_term::RegoTermKind};

    #[derive(Debug)]
    pub struct RegoRef {
        parts: Vec<RegoRefPart>,
    }

    impl Clone for RegoRef {
        fn clone(&self) -> Self {
            let mut cloned_parts: Vec<RegoRefPart> = vec![];
            for part in self.parts.iter() {
                cloned_parts.push(part.clone());
            }

            return RegoRef {
                parts: cloned_parts,
            };
        }
    }

    impl RegoRef {
        pub fn parse_from_data(data: RegoRefPart) -> Option<RegoRef> {
            if data.kind == RegoTermKind::Ref {
                Some(RegoRef { parts: vec![data] })
            } else {
                None
            }
        }
        // fn convert_to_full_ref_string(parts: Vec<RegoRefPart>) -> String {
        //     parts
        //         .iter()
        //         .map(|part| format!("{}:{}", part.kind, part.value))
        //         .collect::<Vec<String>>()
        //         .join(".")
        // }
        pub fn new(parts: Vec<RegoRefPart>) -> RegoRef {
            return RegoRef { parts };
        }
    }
}
