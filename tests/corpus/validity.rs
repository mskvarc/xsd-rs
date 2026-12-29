//! The vectors of every built-in datatype, run against the check that the crate makes of a literal.

use crate::{
    collection::Collection,
    definition::ExpandedName,
    rulings::Rulings,
    runner::{Implementation, run},
    vector::{Context, Relation, TypedLiteral},
};
use xsd_rs::{
    Context as Declarations,
    Datatype,
    Error,
    XsdType,
    binary::{Base64Binary, HexBinary},
    literal::Lexical,
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The check of the literals of one datatype. It knows no values, so every other question stays without an answer.
struct Check(fn(&str, &Context) -> bool);

impl Implementation for Check {
    fn is_valid(&self, literal: &str, context: &Context) -> Option<bool> {
        Some(self.0(literal, context))
    }

    fn canonical(&self, _literal: &str, _context: &Context) -> Option<String> {
        None
    }

    fn holds(&self, _literal: &str, _relation: Relation, _other: &TypedLiteral, _context: &Context) -> Option<bool> {
        None
    }
}

/// Whether the text is in the lexical space of `T`, whatever is declared.
fn is_literal<T: XsdType>(text: &str, _context: &Context) -> bool {
    Lexical::<T>::new(text).is_ok()
}

/// Whether the text has a value of `T` where the declarations that it depends on are listed, and otherwise whether it is in the
/// lexical space.
fn has_value<T: XsdType>(text: &str, context: &Context, is_listed: bool) -> bool {
    if is_listed {
        xsd_rs::parse_in::<T>(text, &declarations(context)).is_ok()
    } else {
        is_literal::<T>(text, context)
    }
}

/// As [`has_value`], for the namespace of a name.
fn is_name(text: &str, context: &Context) -> bool {
    has_value::<QName>(text, context, context.namespaces.is_some())
}

/// As [`has_value`], for the names of unparsed entities.
fn is_entity<T: XsdType>(text: &str, context: &Context) -> bool {
    has_value::<T>(text, context, context.entities.is_some())
}

/// As [`is_name`], for the names of notations. The datatype itself has no literals, so a name is held to `xs:QName` where no
/// notations are listed.
fn is_notation(text: &str, context: &Context) -> bool {
    let is_name = is_name(text, context);
    let Some(notations) = &context.notations else { return is_name };
    let name = |notation: &ExpandedName| QName::new(notation.namespace.as_deref().unwrap_or_default(), &notation.local);
    let names = notations.iter().map(name).collect::<Result<Vec<_>, Error>>().unwrap();
    let declared = names.into_iter().fold(declarations(context), Declarations::notation);
    is_name && Notation::resolve(text, &declared).is_ok()
}

/// The namespaces and the entities of a vector. Nothing else is declared.
pub(crate) fn declarations(context: &Context) -> Declarations<'_> {
    let namespaces = context.namespaces.iter().flatten();
    let bound = namespaces.fold(Declarations::new(), |declarations, (prefix, name)| declarations.namespace(prefix, name));
    let entities = context.entities.iter().flatten();
    entities.fold(bound, |declarations, name| declarations.unparsed_entity(name))
}

/// The check of the literals of a datatype. `None` for the two special ones, since no type of Rust stands for
/// them.
fn check(datatype: Datatype) -> Option<Check> {
    Some(Check(match datatype {
        Datatype::AnySimpleType | Datatype::AnyAtomicType => return None,
        Datatype::String => is_literal::<XmlString>,
        Datatype::Boolean => is_literal::<bool>,
        Datatype::Decimal => is_literal::<Decimal>,
        Datatype::Float => is_literal::<Float>,
        Datatype::Double => is_literal::<Double>,
        Datatype::Duration => is_literal::<Duration>,
        Datatype::DateTime => is_literal::<DateTime>,
        Datatype::Time => is_literal::<Time>,
        Datatype::Date => is_literal::<Date>,
        Datatype::GYearMonth => is_literal::<GYearMonth>,
        Datatype::GYear => is_literal::<GYear>,
        Datatype::GMonthDay => is_literal::<GMonthDay>,
        Datatype::GDay => is_literal::<GDay>,
        Datatype::GMonth => is_literal::<GMonth>,
        Datatype::HexBinary => is_literal::<HexBinary>,
        Datatype::Base64Binary => is_literal::<Base64Binary>,
        Datatype::AnyUri => is_literal::<AnyUri>,
        Datatype::QName => is_name,
        Datatype::Notation => is_notation,
        Datatype::NormalizedString => is_literal::<NormalizedString>,
        Datatype::Token => is_literal::<Token>,
        Datatype::Language => is_literal::<Language>,
        Datatype::NmToken => is_literal::<NmToken>,
        Datatype::NmTokens => is_literal::<NmTokens>,
        Datatype::Name => is_literal::<Name>,
        Datatype::NcName => is_literal::<NcName>,
        Datatype::Id => is_literal::<Id>,
        Datatype::IdRef => is_literal::<IdRef>,
        Datatype::IdRefs => is_literal::<IdRefs>,
        Datatype::Entity => is_entity::<Entity>,
        Datatype::Entities => is_entity::<Entities>,
        Datatype::Integer => is_literal::<Integer>,
        Datatype::NonPositiveInteger => is_literal::<NonPositiveInteger>,
        Datatype::NegativeInteger => is_literal::<NegativeInteger>,
        Datatype::Long => is_literal::<i64>,
        Datatype::Int => is_literal::<i32>,
        Datatype::Short => is_literal::<i16>,
        Datatype::Byte => is_literal::<i8>,
        Datatype::NonNegativeInteger => is_literal::<NonNegativeInteger>,
        Datatype::UnsignedLong => is_literal::<u64>,
        Datatype::UnsignedInt => is_literal::<u32>,
        Datatype::UnsignedShort => is_literal::<u16>,
        Datatype::UnsignedByte => is_literal::<u8>,
        Datatype::PositiveInteger => is_literal::<PositiveInteger>,
        Datatype::YearMonthDuration => is_literal::<YearMonthDuration>,
        Datatype::DayTimeDuration => is_literal::<DayTimeDuration>,
        Datatype::DateTimeStamp => is_literal::<DateTimeStamp>,
    }))
}

#[test]
fn every_vector_of_validity_agrees_with_the_check_of_the_literal() {
    let (collection, rulings) = (Collection::load().unwrap(), Rulings::load().unwrap());
    let (mut answered, mut faults) = (0, Vec::new());
    for datatype in Datatype::all() {
        let Some(check) = check(datatype) else { continue };
        let report = run(&collection, &rulings, datatype.name(), &check);
        let asked = report.passed + report.ruled + report.failed.len();
        println!("{datatype}: {} passed, {} ruled, {} failed", report.passed, report.ruled, report.failed.len());
        assert!(asked >= 200, "{datatype} has only {asked} questions");
        answered += asked;
        faults.extend(report.failed);
    }
    assert!(faults.is_empty(), "{} of {answered} answers are wrong:\n{}", faults.len(), faults.join("\n"));
}
