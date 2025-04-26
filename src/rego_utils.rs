pub mod rego_utils {
    use crate::rego_term::rego_term::RegoTerm;

    pub enum ExpressionDataTermEnum {
        List(Vec<RegoTerm>),
        Single(RegoTerm),
    }

    pub struct ExpressionData {
        pub negated: bool,
        pub terms: ExpressionDataTermEnum,
    }

    pub enum RegoOperators {
        Eq,
        Equal,
        NotEqual,
        GreaterThan,
        GreaterThanOrEqual,
        LessThan,
        LessThanOrEqual,
    }

    impl RegoOperators {
        pub fn as_str(&self) -> String {
            match self {
                RegoOperators::Eq => String::from("="),
                RegoOperators::Equal => String::from("="),
                RegoOperators::NotEqual => String::from("!="),
                RegoOperators::GreaterThan => String::from(">"),
                RegoOperators::GreaterThanOrEqual => String::from(">="),
                RegoOperators::LessThan => String::from("<"),
                RegoOperators::LessThanOrEqual => String::from("<="),
            }
        }
        pub fn from_str(key: &str) -> Option<RegoOperators> {
            match key {
                "=" => Some(RegoOperators::Eq),
                "!=" => Some(RegoOperators::NotEqual),
                ">" => Some(RegoOperators::GreaterThan),
                ">=" => Some(RegoOperators::GreaterThanOrEqual),
                "<" => Some(RegoOperators::LessThan),
                "<=" => Some(RegoOperators::LessThanOrEqual),
                _ => None,
            }
        }
        pub fn match_str(key: &str) -> bool {
            match key {
                "=" => true,
                "!=" => true,
                ">" => true,
                ">=" => true,
                "<" => true,
                "<=" => true,
                _ => false,
            }
        }
        pub fn from_rego_operator(key: &str) -> Option<String> {
            match key {
                "eq" => Some("=".to_string()),
                "equal" => Some("=".to_string()),
                "neq" => Some("!=".to_string()),
                "lt" => Some("<".to_string()),
                "gt" => Some(">".to_string()),
                "lte" => Some(">=".to_string()),
                "gte" => Some("<=".to_string()),
                _ => None,
            }
        }
    }
}
