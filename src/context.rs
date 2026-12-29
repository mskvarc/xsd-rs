//! What a literal alone does not say.

use crate::{
    error::ErrorKind,
    name::QName,
    temporal::{DateTimeStamp, TimezoneOffset},
    xml_chars,
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    sync::Arc,
};
use core::{
    marker::PhantomData,
    panic::{RefUnwindSafe, UnwindSafe},
};

/// The namespace of the prefix `xml` (Namespaces in XML 1.0 section 3).
const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";

/// The context that every operation without one uses.
pub(crate) static PARTIAL: Context<'static> = Context::partial();

/// What a document says about its literals, such as the namespace behind a prefix.
///
/// A context holds namespace bindings, notations, unparsed entities, the implicit time zone and the current time. Most
/// datatypes never need any of it. `xs:QName`, `xs:NOTATION`, `xs:ENTITY` and assertions do. An operation whose answer
/// can depend on a context has a second form that takes one, with a name that ends in `_in`. The plain form uses
/// [`Context::partial`].
///
/// ```
/// use xsd_rs::{Context, error::ErrorKind, name::QName};
///
/// let context = Context::new().namespace("ex", "http://example.org/");
/// let name: QName = xsd_rs::parse_in("ex:colour", &context)?;
/// assert_eq!(name.namespace(), Some("http://example.org/"));
/// assert_eq!(name.local_part(), "colour");
///
/// let kind = |context: &Context| {
///     xsd_rs::parse_in::<QName>("dc:title", context).map_err(|error| error.kind())
/// };
/// assert_eq!(kind(&context), Err(ErrorKind::Undeclared));
/// assert_eq!(kind(&Context::partial()), Err(ErrorKind::NeedsContext));
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// A context tells an undeclared name from one that it doesn't know about. With [`Context::new`], a prefix that you
/// didn't add is [`Undeclared`](crate::error::ErrorKind::Undeclared), so the literal is refused. With
/// [`Context::partial`] it is [`NeedsContext`](crate::error::ErrorKind::NeedsContext), which says nothing about the
/// literal. A method that adds a fact changes no other answer.
///
/// `validate_in` and `parse_in` refuse a name that the context says is undeclared. A name that the context doesn't know
/// about is an error for `parse_in` alone, because it has no value to return. `validate` doesn't ask a context, so the
/// form of a name is enough for it. [`SimpleType`](crate::SimpleType) has every method that ends in `_in`, and
/// [`Datatype`](crate::Datatype) has the ones that a built-in datatype needs.
///
/// Prefixes, namespace names and entities are borrowed, so while you read an XML document, each element can have a
/// context that borrows from the document. A clone copies none of these texts. Start the context of a child element as
/// a clone of its parent's.
#[doc(alias("namespaces", "prefixes"))]
#[derive(Clone, Debug)]
#[must_use]
pub struct Context<'a> {
    /// What it means that one of the fields below does not hold a name.
    absent: Absent,
    /// The namespace name of each prefix. It is `None` for a prefix that is known to have none. The empty prefix has the
    /// default namespace.
    namespaces: BTreeMap<&'a str, Option<&'a str>>,
    /// The notations that are declared, as the namespace names under each local part. That of a notation in no namespace is
    /// empty. A clone shares them, because they own their texts.
    notations: Option<Arc<BTreeMap<String, BTreeSet<String>>>>,
    /// The names of the unparsed entities that are declared.
    unparsed_entities: BTreeSet<&'a str>,
    /// The offset that an assertion gives to a date or time without one.
    #[cfg_attr(not(feature = "assertions"), expect(dead_code, reason = "assertions alone ask for it"))]
    pub(crate) implicit_timezone: TimezoneOffset,
    /// The current time of an assertion. `None` stands for that of the system clock.
    #[cfg_attr(not(feature = "assertions"), expect(dead_code, reason = "assertions alone ask for it"))]
    pub(crate) current_date_time: Option<DateTimeStamp>,
    /// Keeps room for a resolver, which would otherwise change what the borrow checker accepts.
    resolver: PhantomData<Arc<Resolver<'a>>>,
}

/// What a context says about a name that was not added to it.
#[derive(Clone, Copy, Debug)]
enum Absent {
    /// Nothing is known about it.
    Unknown,
    /// It is not declared.
    Undeclared,
}

/// A closure that gives the namespace name of a prefix. It returns an owned text, because one that lends its text would
/// tie every [`Context`] to one exact lifetime.
///
/// A closure can use what it borrows when it is dropped, so a context has to go before the texts it borrows.
///
/// ```compile_fail,E0597
/// use xsd_rs::Context;
///
/// let context;
/// let name = String::from("http://example.org/");
/// context = Context::new().namespace("ex", &name);
/// ```
type Resolver<'a> = dyn Fn(&str) -> Option<String> + Send + Sync + UnwindSafe + RefUnwindSafe + 'a;

impl<'a> Context<'a> {
    /// A context for when you don't know every declaration. A name that you didn't add stays open, while
    /// [`Context::new`] treats it as undeclared.
    ///
    /// The implicit time zone is UTC, and the current time comes from the system clock. Without the feature `std`, and
    /// on a target without a clock such as `wasm32-unknown-unknown`, the current time is unknown.
    pub const fn partial() -> Context<'a> {
        Context {
            absent: Absent::Unknown,
            namespaces: BTreeMap::new(),
            notations: None,
            unparsed_entities: BTreeSet::new(),
            implicit_timezone: TimezoneOffset::UTC,
            current_date_time: None,
            resolver: PhantomData,
        }
    }

    /// A context for when you know every declaration. A name that you didn't add is undeclared, while
    /// [`Context::partial`] leaves it open.
    ///
    /// The implicit time zone and the current time are those of [`Context::partial`].
    pub fn new() -> Context<'a> {
        Context {
            absent: Absent::Undeclared,
            ..Context::partial()
        }
    }

    /// Binds `prefix` to the namespace `name`, replacing an earlier binding.
    ///
    /// An empty name removes the binding. For the default namespace, that is the rule of Namespaces in XML 1.0 section
    /// 6.2. For a prefix it's a choice of this crate, because section 5 of that document doesn't let a document write
    /// it. A name with a character that XML forbids removes the binding too.
    ///
    /// The prefixes `xml` and `xmlns` have the meaning of Namespaces in XML 1.0 in every context, and binding them
    /// changes nothing. No name can use `xmlns`, so it counts as undeclared.
    ///
    /// The empty prefix is the default namespace, so `namespace("", name)` is `default_namespace(name)`. Write a prefix
    /// without its colon. A prefix that isn't a valid `xs:NCName` can't occur in a literal, so binding it changes
    /// nothing.
    ///
    /// ```
    /// use xsd_rs::{Context, name::QName};
    ///
    /// let parent = Context::new().namespace("", "http://example.org/orders");
    /// let child = parent.clone().namespace("p", "http://example.org/prices");
    /// let price: QName = xsd_rs::parse_in("p:price", &child)?;
    /// assert_eq!(price.namespace(), Some("http://example.org/prices"));
    /// let order: QName = xsd_rs::parse_in("order", &child)?;
    /// assert_eq!(order.namespace(), Some("http://example.org/orders"));
    /// assert!(xsd_rs::parse_in::<QName>("p:price", &parent).is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("prefix", "bind"))]
    pub fn namespace(mut self, prefix: &'a str, name: &'a (impl AsRef<str> + ?Sized)) -> Context<'a> {
        let name = Some(name.as_ref()).filter(|name| !name.is_empty() && xml_chars::string(name).is_ok());
        self.namespaces.insert(prefix, name);
        self
    }

    /// Sets the namespace of names without a prefix. An empty name means that they have none.
    ///
    /// ```
    /// use xsd_rs::{Context, name::QName};
    ///
    /// let context = Context::new().default_namespace("http://example.org/");
    /// let name: QName = xsd_rs::parse_in("colour", &context)?;
    /// assert_eq!(name.namespace(), Some("http://example.org/"));
    ///
    /// let name: QName = xsd_rs::parse_in("colour", &Context::new())?;
    /// assert_eq!(name.namespace(), None);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    pub fn default_namespace(self, name: &'a (impl AsRef<str> + ?Sized)) -> Context<'a> {
        self.namespace("", name)
    }

    /// Declares a notation, so that [`Notation::resolve`](crate::name::Notation::resolve) and an enumeration of
    /// `xs:NOTATION` accept its name.
    pub fn notation(mut self, name: QName) -> Context<'a> {
        let (namespace, local_part) = name.into_parts();
        let notations = Arc::make_mut(self.notations.get_or_insert_default());
        notations
            .entry(local_part.into())
            .or_default()
            .insert(namespace.map(String::from).unwrap_or_default());
        self
    }

    /// Declares an unparsed entity, so that a literal of `xs:ENTITY` can name it.
    ///
    /// A name that isn't a valid `xs:NCName` can't occur in a literal, so declaring it changes nothing.
    ///
    /// ```
    /// use xsd_rs::{Context, name::Entity};
    ///
    /// let context = Context::new().unparsed_entity("logo");
    /// let entity: Entity = xsd_rs::parse_in("logo", &context)?;
    /// assert_eq!(entity, "logo");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    pub fn unparsed_entity(mut self, name: &'a str) -> Context<'a> {
        self.unparsed_entities.insert(name);
        self
    }

    /// Sets the offset that an assertion assumes for a date or time without one.
    ///
    /// The Recommendation leaves this choice to the crate, and it's UTC unless you set another. The time of the system
    /// clock is given at this offset too, so `current-date()` is the day there.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::{Context, Datatype, definition::Assertion, temporal::TimezoneOffset};
    ///
    /// let before_noon = Assertion::new("$value lt xs:time('12:00:00Z')")
    ///     .namespace("xs", "http://www.w3.org/2001/XMLSchema");
    /// let morning = Datatype::Time.restrict().assertion(before_noon).build()?;
    /// assert!(morning.validate("12:30:00").is_err());
    ///
    /// let berlin = TimezoneOffset::from_minutes(60).ok_or("beyond 14 hours")?;
    /// let context = Context::partial().implicit_timezone(berlin);
    /// assert!(morning.validate_in("12:30:00", &context).is_ok());
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn implicit_timezone(self, offset: TimezoneOffset) -> Context<'a> {
        Context {
            implicit_timezone: offset,
            ..self
        }
    }

    /// Sets the current time in assertions, in place of the system clock.
    ///
    /// `current-dateTime()`, `current-date()` and `current-time()` return it with its own offset. If you don't set it,
    /// one call reads the clock at most once, so all items of a list are checked at the same time.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::{Context, Datatype};
    ///
    /// let past = Datatype::Date
    ///     .restrict()
    ///     .assertion("$value lt current-date()")
    ///     .build()?;
    /// let context = Context::partial().current_date_time(xsd_rs::parse("2025-06-01T12:00:00Z")?);
    /// assert!(past.validate_in("2025-05-31", &context).is_ok());
    /// assert!(past.validate_in("2025-06-02", &context).is_err());
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn current_date_time(self, now: DateTimeStamp) -> Context<'a> {
        Context {
            current_date_time: Some(now),
            ..self
        }
    }

    /// Whether the context can say of a name that it is not declared. The prefix `xmlns` does not count, because that one is
    /// refused without asking what the context holds.
    pub(crate) fn refuses_names(&self) -> bool {
        match self.absent {
            Absent::Unknown => self.namespaces.values().any(Option::is_none),
            Absent::Undeclared => true,
        }
    }

    /// The namespace name of a prefix, or the default namespace for the empty prefix.
    ///
    /// `xml` always has the same one, and `xmlns` never stands in a name (Namespaces in XML 1.0 section 3).
    ///
    /// # Errors
    ///
    /// Returns [`Undeclared`](ErrorKind::Undeclared) when there is none, and [`NeedsContext`](ErrorKind::NeedsContext)
    /// when that is not known.
    pub(crate) fn namespace_of(&self, prefix: &str) -> Result<&'a str, ErrorKind> {
        match prefix {
            "xml" => Ok(XML_NAMESPACE),
            "xmlns" => Err(ErrorKind::Undeclared),
            other => match self.namespaces.get(other) {
                Some(name) => name.ok_or(ErrorKind::Undeclared),
                None => Err(self.missing()),
            },
        }
    }

    /// Checks that a notation is declared.
    ///
    /// # Errors
    ///
    /// As [`namespace_of`](Context::namespace_of).
    pub(crate) fn check_notation(&self, name: &QName) -> Result<(), ErrorKind> {
        let namespaces = self.notations.as_ref().and_then(|notations| notations.get(name.local_part()));
        let is_declared = namespaces.is_some_and(|names| names.contains(name.namespace().unwrap_or_default()));
        if is_declared { Ok(()) } else { Err(self.missing()) }
    }

    /// Checks that an unparsed entity is declared.
    ///
    /// # Errors
    ///
    /// As [`namespace_of`](Context::namespace_of).
    pub(crate) fn check_unparsed_entity(&self, name: &str) -> Result<(), ErrorKind> {
        if self.unparsed_entities.contains(name) { Ok(()) } else { Err(self.missing()) }
    }

    /// The kind of the error for a name that the context does not hold.
    fn missing(&self) -> ErrorKind {
        match self.absent {
            Absent::Unknown => ErrorKind::NeedsContext,
            Absent::Undeclared => ErrorKind::Undeclared,
        }
    }
}

/// A context without declarations, the same as [`Context::new`].
impl<'a> Default for Context<'a> {
    fn default() -> Context<'a> {
        Context::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::{Context, name::QName};
    use alloc::sync::Arc;

    #[test]
    fn a_clone_shares_the_notations_until_it_gets_one_of_its_own() {
        let name = |local_part| QName::new("http://example.org/", local_part).unwrap();
        let parent = Context::new().notation(name("gif"));
        let child = parent.clone().namespace("p", "http://example.org/").unparsed_entity("logo");
        assert!(Arc::ptr_eq(parent.notations.as_ref().unwrap(), child.notations.as_ref().unwrap()));
        let child = child.notation(name("png"));
        let holds = |context: &Context<'_>| ["gif", "png"].map(|local_part| context.check_notation(&name(local_part)).is_ok());
        assert_eq!([holds(&parent), holds(&child)], [[true, false], [true, true]]);
    }
}
