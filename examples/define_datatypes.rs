//! How do I check the fields of a form and say why one is refused?
//!
//! You need this for input with rules of its own, such as a percentage or a postcode. Define a datatype for each field
//! once, and use it for every form.
//!
//! The reason in an error is good enough to show for a number that is too large. For a pattern it isn't, because it has
//! the regular expression in it. `error.facet()` says which rule refused the text, so you can use words of your own there.
//! In a list, show the item as well. Otherwise people have to look for it.

use xsd_rs::{Datatype, SimpleType, definition::DefinitionError, facet::FacetKind};

/// Returns what is wrong with the text of a field, or `None` if it is valid. If there is a pattern, `form` says in words
/// what it asks for.
fn complaint(datatype: &SimpleType, form: &str, text: &str) -> Option<String> {
    let text = datatype.normalize_white_space(text);
    let error = datatype.validate(&text).err()?;
    let part = error.item_range().and_then(|item| text.get(item)).unwrap_or(&text);
    Some(match error.facet() {
        Some(FacetKind::Pattern) => format!("`{part}` isn't {form}"),
        _ => format!("`{part}` isn't possible, because {}", error.reason()),
    })
}

fn main() -> Result<(), DefinitionError> {
    let postcode = Datatype::Token.restrict().pattern("[0-9]{5}").build()?;
    let price = Datatype::Decimal.restrict().min_exclusive(0).fraction_digits(2).build()?;
    let percentage = Datatype::Integer.restrict().min_inclusive(0).max_inclusive(100).build()?;
    let shares = SimpleType::list_of(&percentage)?;

    for (datatype, text, expected) in [
        (&postcode, " 10115 ", None),
        (&postcode, "1011", Some("`1011` isn't five digits")),
        (&price, "12.50", None),
        (&price, "0", Some("`0` isn't possible, because every value is above 0")),
        (&percentage, "many", Some("`many` isn't possible, because a digit is expected")),
        (&shares, "10 25 65", None),
        (&shares, "10 25 165", Some("`165` isn't possible, because the largest value is 100")),
    ] {
        let complaint = complaint(datatype, "five digits", text);
        assert_eq!(complaint.as_deref(), expected);
        println!("{text:?}: {}", complaint.unwrap_or_else(|| "fine".to_owned()));
    }
    Ok(())
}
