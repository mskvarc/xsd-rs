//! How do I show a person where the mistake in a date is?
//!
//! You need this when people type dates into a form or a file. An error has the reason and the position, so you can print
//! the text and put a mark under the mistake. The same function works for every other datatype.
//!
//! The position counts bytes. If you print a mark after that many spaces, it is too far to the right behind an `é`, so
//! count the characters in front of the position. Don't rely on a position either. A number that is too large is wrong as
//! a whole, and its error has none.

use xsd_rs::Datatype;

/// Returns the text with a mark under the mistake and the reason below it, or `None` if the text is valid.
fn report(datatype: Datatype, text: &str) -> Option<String> {
    let error = datatype.validate(text).err()?;
    let start = error.position().and_then(|position| text.get(..position));
    let mark = start.map(|start| format!("{}^\n", " ".repeat(start.chars().count())));
    Some(format!("{text}\n{}{}", mark.unwrap_or_default(), error.reason()))
}

fn main() {
    assert_eq!(report(Datatype::Date, "2002-10-10"), None);
    for (datatype, text, expected) in [
        (Datatype::Date, "2002-02-30", "2002-02-30\n        ^\nFebruary 2002 has 28 days"),
        (Datatype::Date, "2002-1-10", "2002-1-10\n      ^\na digit is expected"),
        // The space is the sixth character and the eighth byte.
        (Datatype::NcName, "größe x", "größe x\n     ^\na character that a name can hold is expected"),
        (Datatype::UnsignedByte, "300", "300\nthe number is not an integer from 0 to 255"),
    ] {
        let report = report(datatype, text);
        assert_eq!(report.as_deref(), Some(expected));
        println!("{}\n", report.unwrap_or_default());
    }

    // No operation removes whitespace. For a text from a form, make that a step of its own.
    let typed = " 2002-10-10 ";
    assert!(report(Datatype::Date, typed).is_some());
    assert_eq!(report(Datatype::Date, &Datatype::Date.normalize_white_space(typed)), None);
}
