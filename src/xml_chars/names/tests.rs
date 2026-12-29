use crate::{
    scan::fault::{Expected, Fault},
    xml_chars::{
        is_name_char,
        is_name_start_char,
        names::{name, nc_name, nm_token, q_name},
    },
};
use alloc::{format, string::String};

#[test]
fn ch_4_names_follow_their_characters() {
    let mut text = String::new();
    for character in '\0'..=char::MAX {
        text.clear();
        text.push(character);
        assert_eq!(name(&text).is_ok(), is_name_start_char(character), "{text:?}");
        assert_eq!(nm_token(&text).is_ok(), is_name_char(character), "{text:?}");
        text.insert(0, 'a');
        assert_eq!(name(&text).is_ok(), is_name_char(character), "{text:?}");
    }
    assert_eq!((name("").is_ok(), nm_token("").is_ok()), (false, false));
}

#[test]
fn ch_5_only_a_qualified_name_has_a_colon_and_only_one() {
    for character in '\0'..=char::MAX {
        let text = format!("a{character}");
        assert_eq!(nc_name(&text).is_ok(), is_name_char(character) && character != ':', "{text:?}");
    }
    assert_eq!(q_name("a"), Ok((None, "a")));
    assert_eq!(q_name("_p:é-1"), Ok((Some("_p"), "é-1")));
}

#[test]
fn ch_5_a_character_has_the_same_place_in_a_long_name() {
    // The texts are longer than the blocks of a kernel, and the character stands at each place of one.
    for (before, after) in [
        ("abcdefghijklmnop", "qrstuvw"),
        ("名前", "住所電話番号東京大阪"),
        ("имя", "é.7-_ßαβγδεζηθικλμνξοπρστυ"),
    ] {
        for (place, character) in ('\0'..=char::MAX).enumerate() {
            let text = format!("{before}{}{character}{after}{after}", "x".repeat(place % 17));
            let position = text.len() - character.len_utf8() - 2 * after.len();
            let (with_colon, without_colon) = (is_name_char(character), is_name_char(character) && character != ':');
            assert_eq!(
                name(&text).map_err(|fault| fault.position),
                if with_colon { Ok(()) } else { Err(position) },
                "{text:?}"
            );
            assert_eq!(nm_token(&text).is_ok(), with_colon, "{text:?}");
            assert_eq!(
                nc_name(&text).map_err(|fault| fault.position),
                if without_colon { Ok(()) } else { Err(position) },
                "{text:?}"
            );
        }
    }
}

#[test]
fn ch_5_a_qualified_name_is_two_names_with_a_colon() {
    // Every text of up to six of these pieces, alone and behind texts up to and beyond the 32 bytes that are read at once.
    let pieces = ["a", ":", "_", "1", "-", " ", "é", "\u{d7}"];
    for length in 0..=6 {
        for number in 0..8_usize.pow(length) {
            let text = (0..length).map(|place| pieces[number >> (3 * place) & 7]).collect::<String>();
            for front in ["", "abcdefghijk", "p:bcdefghijklmnopqrstuvwxyz", "bcdefghijklmnopqrstuvwxyzbcdefghi"] {
                let text = format!("{front}{text}");
                let expected = match text.split_once(':') {
                    None => nc_name(&text).is_ok().then_some((None, text.as_str())),
                    Some((prefix, local_part)) => (nc_name(prefix).is_ok() && nc_name(local_part).is_ok()).then_some((Some(prefix), local_part)),
                };
                assert_eq!(q_name(&text).ok(), expected, "{text:?}");
            }
        }
    }
}

#[test]
fn a_name_is_refused_at_the_character_that_does_not_belong_to_it() {
    let position = |result: Result<(), Fault>| result.map_err(|fault| (fault.position, fault.reason));
    assert_eq!(position(name("")), Err((0, Expected::NameStart)));
    assert_eq!(position(name("1a")), Err((0, Expected::NameStart)));
    assert_eq!(position(name("é\u{2028}b")), Err((2, Expected::NameCharacter)));
    assert_eq!(position(name("a:b:c")), Ok(()));
    assert_eq!(position(nc_name("a:b")), Err((1, Expected::Colon)));
    assert_eq!(position(nc_name(":a")), Err((0, Expected::NameStart)));
    assert_eq!(position(nm_token("")), Err((0, Expected::NameCharacter)));
    assert_eq!(position(nm_token("-a b")), Err((2, Expected::NameCharacter)));
}

#[test]
fn a_qualified_name_is_refused_at_the_first_fault_of_either_part() {
    let position = |literal| q_name(literal).map_err(|fault| (fault.position, fault.reason));
    assert_eq!(position(""), Err((0, Expected::NameStart)));
    assert_eq!(position(":a"), Err((0, Expected::NameStart)));
    assert_eq!(position("a:"), Err((2, Expected::NameStart)));
    assert_eq!(position("é:1a"), Err((3, Expected::NameStart)));
    assert_eq!(position("a:b:c"), Err((3, Expected::Colon)));
    assert_eq!(position("a b"), Err((1, Expected::NameCharacter)));
    assert_eq!(position("a:b c"), Err((3, Expected::NameCharacter)));
}
