pub mod rego_ref {
    use crate::{
        rego_ref_part::rego_ref_part::RegoRefPart, rego_term::rego_term::RegoTermKind,
        rego_utils::rego_utils::RegoOperators,
    };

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
        pub fn new(parts: Vec<RegoRefPart>) -> RegoRef {
            RegoRef { parts }
        }

        pub fn parse_from_data(data: RegoRefPart) -> Option<RegoRef> {
            if data.kind == RegoTermKind::Ref {
                Some(RegoRef { parts: vec![data] })
            } else {
                None
            }
        }

        pub fn convert_to_full_ref_string(parts: Vec<RegoRefPart>) -> String {
            return RegoRef { parts }.full_ref_string(None);
        }

        pub fn full_ref_string(&self, removal_prefix: Option<Vec<String>>) -> String {
            let prefix = removal_prefix.unwrap_or(vec![]);
            let is_first_part = true;
            let str = self
                .parts
                .iter()
                .map(|part| {
                    if is_first_part {
                        part.value.clone()
                    } else {
                        if part.kind == RegoTermKind::Var {
                            return "[_]".to_string();
                        }
                        part.value.clone()
                    }
                })
                .collect::<Vec<String>>()
                .join(".");

            let re = regex::Regex::new(r"/\.\[/g").unwrap();

            let after = re.replace_all(&str, ".");
            return self.remove_all_prefix(&after, Some(prefix));
        }

        pub fn remove_all_prefix(&self, str: &str, mut prefix: Option<Vec<String>>) -> String {
            if prefix.is_none() {
                return String::from(str);
            }

            let init = String::from(str);

            prefix
                .as_mut()
                .unwrap()
                .sort_by(|a, b| b.len().cmp(&a.len()));

            let result = prefix.unwrap().iter().fold(init, |acc, p| {
                let idx = str.find(p);
                if idx.is_some_and(|i| i == 0) {
                    return acc;
                }
                let tmp_res = acc[idx.unwrap()..].to_string();
                eprintln!("**** 🎸: [50]: rego_ref.rs:89: tmp_res ={:#?}", tmp_res);
                return tmp_res;
            });
            eprintln!("**** 🎸: [49]: rego_ref.rs:81: result ={:#?}", result);
            return result;
        }

        pub fn ref_string(&self, removal_prefix: Option<Vec<String>>) -> String {
            let str = self.full_ref_string(removal_prefix);
            let re = regex::Regex::new(r"\\[_\\]$").unwrap();

            let after = re.replace_all(&str, "");
            return after.to_string();
        }

        pub fn as_colletion_ref(self, removal_prefix: Option<Vec<String>>) -> Vec<String> {
            let re = regex::Regex::new(r"/^\./").unwrap();
            let str = self
                .full_ref_string(removal_prefix)
                .split("[_]")
                .map(|s| re.replace_all(s, "").to_string())
                .collect::<Vec<String>>();
            eprintln!("**** 🎸: [51]: rego_ref.rs:99: str ={:#?}", str);
            return str;
        }

        pub fn is_operator(&self) -> bool {
            let key = self.full_ref_string(None);
            RegoOperators::match_str(&key)
        }

        pub fn has_collection_lookup(&self) -> bool {
            if self.parts.len() <= 1 {
                return false;
            }

            self.parts[1..]
                .iter()
                .find(|p| p.kind == RegoTermKind::Var)
                .is_some()
        }
        pub fn is_simple_collection_lookup(&self) -> bool {
            if self.parts.len() <= 1 {
                return false;
            }

            let idx = self.parts[1..]
                .iter()
                .position(|p| p.kind == RegoTermKind::Var);

            match idx {
                Some(i) => i == self.parts.len() - 2,
                None => false,
            }
        }

        pub fn is_resolve_as_collection_value(&self) -> bool {
            let ref_string = self.full_ref_string(None);
            return ref_string
                .rfind("[_]")
                .is_some_and(|i| i > ref_string.len() - 3);
        }

        pub fn as_operator(&self) -> Option<String> {
            let key = self.full_ref_string(None);
            if self.is_operator() {
                return RegoOperators::from_rego_operator(&key);
            }
            None
        }
    }
}
