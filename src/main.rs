use rego_ref::rego_ref::RegoRef;
use rego_ref_part::rego_ref_part::RegoRefPart;
use rego_term::rego_term::RegoTermKind;

mod opa_compile_response_parser;
mod rego_exp;
mod rego_ref;
mod rego_ref_part;
mod rego_rule;
mod rego_term;
mod rego_types;
mod rego_utils;

fn main() {
    println!("Hello, world!");
    let res = RegoRef::new(vec![RegoRefPart {
        kind: RegoTermKind::Ref,
        value: String::from("Test"),
    }]);
    println!("res {:?}", res);
}
