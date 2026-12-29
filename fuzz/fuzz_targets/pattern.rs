//! Definitions with any pattern, and any literal under them.
#![no_main]

use libfuzzer_sys::fuzz_target;
use xsd_rs::{
    Datatype,
    SimpleType,
    definition::{DefinitionError, Limits},
};

/// Restricts `xs:string` by a pattern whose compiled form stays small, so that the time goes into many inputs.
fn restricted(pattern: &str) -> Result<SimpleType, DefinitionError> {
    let limits = Limits::new().pattern_size(1 << 18);
    Datatype::String.restrict().pattern(pattern).limits(limits).build()
}

fuzz_target!(|input: (&str, &str)| {
    let (pattern, literal) = input;
    match restricted(pattern) {
        Ok(datatype) => {
            // A group changes nothing, and it can only be beyond a limit that the pattern itself just meets.
            if let Ok(grouped) = restricted(&format!("({pattern})")) {
                assert_eq!(datatype.validate(literal).is_ok(), grouped.validate(literal).is_ok());
            }
        }
        Err(error) => {
            if let Some(position) = error.position() {
                // What stands before the fault is the start of a regular expression, so its only fault is to end there.
                let start = pattern.get(..position).unwrap_or_default();
                assert_eq!(start.len(), position);
                let of_start = restricted(start).err().and_then(|error| error.position());
                assert!(of_start.is_none_or(|end| end == position));
            }
        }
    }
});
