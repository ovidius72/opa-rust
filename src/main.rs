use rego_ref_part::rego_ref_part::RegoRefPart;
use rego_term::rego_term::RegoTermKind;

use crate::rego_ref::rego_ref::RegoRef;
mod opa_compile_response_parser;
mod rego_exp;
mod rego_ref;
mod rego_ref_part;
mod rego_rule;
mod rego_term;
mod rego_types;
mod rego_utils;

// enum RegoDataType {
//     Number(i8),
//     Text(String),
// }

// enum RegoTermValue {
//     Option(RegoDataType),
//     Option(RegoRefPart),
// }

fn main() {
    println!("Hello, world!");
    let res = RegoRef::new(vec![RegoRefPart {
        kind: RegoTermKind::Ref,
        value: String::from("Test"),
    }]);
    println!("res {:?}", res);
}
