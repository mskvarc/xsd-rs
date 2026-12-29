use crate::{
    Context,
    Datatype,
    List,
    SimpleType,
    Value,
    assess::{call::Call, entity::EntityCheck, literal::Reading, text::read_text},
    error::ErrorKind,
    uri::AnyUri,
};
use alloc::vec::Vec;

/// The list of the texts, or the text itself when it is one.
fn texts(texts: &[&str]) -> Value {
    let items = texts.iter().map(|text| Datatype::String.parse(text).unwrap().items().to_vec());
    Value::from(items.flatten().collect::<List>())
}

/// The member type that reads a text first, where the literal has this very value.
fn readers(simple_type: &SimpleType, value: &Value, context: &Context<'_>) -> Result<Option<Vec<Datatype>>, ErrorKind> {
    let call = Call::new(context);
    let read = read_text(simple_type, value.items(), call.accepting(EntityCheck::Declared));
    let types = |reading: Reading| {
        let assessed = reading.as_assessed(simple_type);
        let types = (0..value.items().len()).map(|index| assessed.writing_type(index).nearest_built_in());
        types.collect()
    };
    read.map(|reading| reading.map(types)).map_err(|error| error.kind())
}

#[test]
fn the_first_member_type_that_accepts_a_text_reads_it() {
    use Datatype::{AnyUri as Reference, Date, Decimal, Integer, NmTokens, String, Token};
    let union_of = |member_types: &[Datatype]| SimpleType::union_of(member_types.iter().copied()).unwrap();
    let nothing = Context::new();
    let words = union_of(&[Token, String]);
    assert_eq!(readers(&words, &texts(&["a"]), &nothing), Ok(Some([Token].into())));
    assert_eq!(readers(&words, &texts(&["a  b"]), &nothing), Ok(Some([String].into())));
    // The number that the first member type reads is another value than the text.
    let number_or_text = union_of(&[Integer, String]);
    assert_eq!(readers(&number_or_text, &texts(&["1"]), &nothing), Ok(None));
    assert_eq!(readers(&number_or_text, &texts(&["a"]), &nothing), Ok(Some([String].into())));
    let nested = SimpleType::union_of([union_of(&[Date]), words.clone()]).unwrap();
    assert_eq!(readers(&nested, &texts(&["a"]), &nothing), Ok(Some([Token].into())));
    // A reference is no string, although both have the literal.
    let reference = Value::from(reference_to("a"));
    assert_eq!(readers(&words, &reference, &nothing), Ok(None));
    assert_eq!(readers(&union_of(&[Decimal, Reference]), &reference, &nothing), Ok(Some([Reference].into())));
    // A text with a space can be read as a list.
    assert_eq!(readers(&union_of(&[NmTokens, String]), &texts(&["a b"]), &nothing), Ok(None));
}

/// The value of `xs:anyURI` with this text.
fn reference_to(text: &str) -> AnyUri {
    crate::parse(text).unwrap()
}

#[test]
fn a_list_of_texts_is_read_whole_under_a_union_alone() {
    use Datatype::{NcName, NmToken, String, Token};
    let words = SimpleType::list_of(SimpleType::union_of([NcName, NmToken]).unwrap()).unwrap();
    let nothing = Context::new();
    let words_or_text = SimpleType::union_of([words.clone(), String.into()]).unwrap();
    assert_eq!(readers(&words_or_text, &texts(&["a", "1"]), &nothing), Ok(Some([NcName, NmToken].into())));
    // The text of the union is one string, and the value has two items.
    assert_eq!(readers(&SimpleType::union_of([Token]).unwrap(), &texts(&["a", "1"]), &nothing), Ok(None));
    // Each item of a list asks its item type.
    assert_eq!(readers(&words, &texts(&["a", "1"]), &nothing), Ok(None));
}

#[test]
fn a_member_type_that_cannot_tell_leaves_open_which_one_reads_a_text() {
    use Datatype::{Entity, Integer, QName, String};
    let name_or_text = SimpleType::union_of([Entity, String]).unwrap();
    let read = |context: &Context<'_>| readers(&name_or_text, &texts(&["logo"]), context);
    assert_eq!(read(&Context::partial()), Err(ErrorKind::NeedsContext));
    assert_eq!(read(&Context::new()), Ok(Some([String].into())));
    assert_eq!(read(&Context::new().unparsed_entity("logo")), Ok(Some([Entity].into())));
    // A literal that no declaration makes valid has no value.
    let name = SimpleType::union_of([QName, Integer]).unwrap();
    assert_eq!(readers(&name, &texts(&["q:a"]), &Context::new()), Ok(None));
    assert_eq!(readers(&name, &texts(&["#"]), &Context::partial()), Ok(None));
}

#[test]
fn a_value_that_is_no_text_can_have_several_literals() {
    let number = SimpleType::union_of([Datatype::Integer, Datatype::Decimal]).unwrap();
    assert_eq!(readers(&number, &Value::from(1), &Context::new()), Ok(None));
    let list = SimpleType::list_of(SimpleType::union_of([Datatype::Integer, Datatype::String]).unwrap()).unwrap();
    let items = [Value::from(1), Value::from(reference_to("a"))];
    assert_eq!(readers(&list, &Value::from(List::from(items.to_vec())), &Context::new()), Ok(None));
}
