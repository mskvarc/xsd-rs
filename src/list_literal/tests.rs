use crate::{
    Datatype,
    Error,
    list_literal::{each_item, make_room, read_items},
    name::{Entities, IdRefs, NmToken, NmTokens},
    scan::fault::{Expected, Fault},
    xml_chars::names::nc_name,
    xsd_type::sealed::{Internal, LexicalMapping},
};
use alloc::{format, string::String, vec, vec::Vec};

/// The items of a text with a single space between each two, read as the section says it.
fn items(text: &str) -> Result<Vec<&str>, Fault> {
    let (mut items, mut position) = (Vec::new(), 0);
    for item in text.split(' ') {
        let offset = item.find(['\t', '\n', '\r']).or(item.is_empty().then_some(0));
        if let Some(offset) = offset {
            let reason = match position {
                0 if text.is_empty() => Expected::Item,
                position if position == text.len() => Expected::WhiteSpace,
                _ => Expected::Separator,
            };
            let position = position + offset;
            return Err(Fault { position, reason }.within(text));
        }
        items.push(item);
        position += item.len() + 1;
    }
    Ok(items)
}

/// Each text of up to six of these pieces, alone and behind texts of about one and two blocks.
fn texts(mut check: impl FnMut(&str)) {
    let pieces = ["a", " ", "1", ":", "\t", "é", "-", "\0"];
    for length in 0..=5 {
        for number in 0..8_usize.pow(length) {
            let text = (0..length).map(|place| pieces[number >> (3 * place) & 7]).collect::<String>();
            for front in ["", "one two three f", "one two three four five six seve"] {
                check(&format!("{front}{text}"));
            }
        }
    }
}

#[test]
fn a_single_space_stands_between_two_items() {
    texts(|text| {
        let expected = items(text).map_err(|fault| Error::lexical(Datatype::NmTokens, fault));
        assert_eq!(read_items(Datatype::NmTokens, text, Ok), expected, "{text:?}");
    });
}

#[test]
fn a_list_of_names_has_the_answer_of_its_items() {
    let internal = || Internal(());
    texts(|text| {
        let nm_tokens = each_item(Datatype::NmTokens, text, |item| NmToken::check(item, internal()), |(), _| ());
        assert_eq!(NmTokens::check(text, internal()), nm_tokens, "{text:?}");
        let are_names = items(text).is_ok_and(|items| items.into_iter().all(|item| nc_name(item).is_ok()));
        assert_eq!(IdRefs::check(text, internal()).is_ok(), are_names, "{text:?}");
        assert_eq!(Entities::check(text, internal()).is_ok(), are_names, "{text:?}");
    });
}

#[test]
fn a_literal_that_is_refused_takes_little_memory() {
    let mut items = Vec::new();
    let literal = ["a", &" ".repeat(1_000_000)].concat();
    make_room(&mut items, &literal, 1);
    items.push('a');
    assert!(items.capacity() <= 2, "{}", items.capacity());
}

#[test]
fn a_long_list_makes_room_for_as_many_items_as_it_has() {
    for (count, item) in [(1, "a"), (600, "a"), (10_000, "ab"), (3_000, "a name of some length without a space")] {
        let literal = vec![item.replace(' ', "-"); count].join(" ");
        let items = read_items(Datatype::NmTokens, &literal, Ok).unwrap();
        assert_eq!((items.len(), items.capacity()), (count, count));
    }
}
