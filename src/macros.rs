/// Defines a validated string type: the lexical form of an XSD datatype.
///
/// Expands to an unsized `str` newtype, its owned `String` buffer, and the
/// error raised when a string fails `validate`, a `fn(&str) -> bool` that
/// decides membership in the lexical space of `xsd:{datatype}`.
///
/// The newtype implements [`Lexical`](crate::lexical::Lexical), conversions
/// and formatting. Comparisons and hashing are the caller's to derive or
/// implement on the newtype, as they may follow the value rather than the
/// spelling; the buffer delegates its own to the newtype.
///
/// Each entry of `parent_forms`, `as_parent: Parent, ParentBuf`, declares
/// that the lexical space is a subset of that of `Parent`, and adds the
/// conversions between the two, and a comparison that follows the `PartialEq`
/// of `Parent`.
macro_rules! str_newtype {
    {
        $(#[$ty_meta:meta])*
        pub struct $ty:ident(str);

        $(#[$buf_meta:meta])*
        pub struct $buf:ident(String);

        pub struct $error:ident;

        datatype: $datatype:literal,
        as_ref: $as_ref:ident,
        validate: $validate:expr
        $(, parent_forms: { $($as_parent:ident: $parent:ty, $parent_buf:ty),* $(,)? })?
        $(,)?
    } => {
        $(#[$ty_meta])*
        #[repr(transparent)]
        pub struct $ty(str);

        #[doc = concat!("Error raised when a string is not an `xsd:", $datatype, "` lexical form.")]
        ///
        /// It holds the rejected input.
        #[derive(Debug)]
        pub struct $error<T = String>(pub T);

        impl<T: ?Sized + ToOwned> $error<&T> {
            /// Takes ownership of the rejected input.
            pub fn into_owned(self) -> $error<T::Owned> {
                $error(self.0.to_owned())
            }
        }

        impl<T: ::core::fmt::Display> ::core::fmt::Display for $error<T> {
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                write!(f, concat!("invalid xsd:", $datatype, " `{}`"), self.0)
            }
        }

        impl<T: ::core::fmt::Debug + ::core::fmt::Display> ::std::error::Error for $error<T> {}

        impl $ty {
            #[doc = concat!("Borrows `input` as an `xsd:", $datatype, "` lexical form.")]
            ///
            #[doc = concat!("Returns [`", stringify!($error), "`] if it is not one.")]
            pub fn new<T: ?Sized + AsRef<str>>(input: &T) -> Result<&Self, $error<&T>> {
                let s = input.as_ref();
                if ($validate)(s) {
                    Ok(unsafe { Self::new_unchecked(s) })
                } else {
                    Err($error(input))
                }
            }

            #[doc = concat!("Borrows `input` as an `xsd:", $datatype, "` lexical form without validation.")]
            ///
            /// # Safety
            ///
            #[doc = concat!("`input` must be an `xsd:", $datatype, "` lexical form.")]
            pub const unsafe fn new_unchecked(input: &str) -> &Self {
                // SAFETY: `Self` is a `repr(transparent)` wrapper of `str`.
                unsafe { &*(input as *const str as *const Self) }
            }

            /// Returns this lexical form as a string slice.
            pub const fn as_str(&self) -> &str {
                &self.0
            }

            /// Returns this lexical form as a byte slice.
            pub const fn as_bytes(&self) -> &[u8] {
                self.0.as_bytes()
            }
        }

        impl $crate::lexical::Lexical for $ty {
            type Error = $error;

            fn parse(value: &str) -> Result<&Self, $error> {
                Self::new(value).map_err($error::into_owned)
            }
        }

        impl AsRef<$ty> for $ty {
            fn as_ref(&self) -> &$ty {
                self
            }
        }

        impl AsRef<str> for $ty {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl AsRef<[u8]> for $ty {
            fn as_ref(&self) -> &[u8] {
                self.0.as_bytes()
            }
        }

        impl ::core::borrow::Borrow<str> for $ty {
            fn borrow(&self) -> &str {
                &self.0
            }
        }

        impl ::core::ops::Deref for $ty {
            type Target = str;

            fn deref(&self) -> &str {
                &self.0
            }
        }

        impl<'a> TryFrom<&'a str> for &'a $ty {
            type Error = $error<&'a str>;

            fn try_from(input: &'a str) -> Result<Self, $error<&'a str>> {
                $ty::new(input)
            }
        }

        impl<'a> From<&'a $ty> for &'a str {
            fn from(value: &'a $ty) -> Self {
                &value.0
            }
        }

        impl ::core::fmt::Display for $ty {
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(&self.0, f)
            }
        }

        impl ::core::fmt::Debug for $ty {
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                ::core::fmt::Debug::fmt(&self.0, f)
            }
        }

        impl ::std::borrow::ToOwned for $ty {
            type Owned = $buf;

            fn to_owned(&self) -> $buf {
                $buf(self.0.to_owned())
            }
        }

        $(#[$buf_meta])*
        #[derive(Clone)]
        pub struct $buf(String);

        impl $buf {
            #[doc = concat!("Creates an owned `xsd:", $datatype, "` lexical form from `input`.")]
            ///
            #[doc = concat!("Returns [`", stringify!($error), "`] if it is not one.")]
            pub fn new(input: String) -> Result<Self, $error> {
                if ($validate)(&input) {
                    Ok(Self(input))
                } else {
                    Err($error(input))
                }
            }

            #[doc = concat!("Creates an owned `xsd:", $datatype, "` lexical form from `input` without validation.")]
            ///
            /// # Safety
            ///
            #[doc = concat!("`input` must be an `xsd:", $datatype, "` lexical form.")]
            pub const unsafe fn new_unchecked(input: String) -> Self {
                Self(input)
            }

            #[doc = concat!("Borrows this lexical form as a [`", stringify!($ty), "`].")]
            pub fn $as_ref(&self) -> &$ty {
                unsafe { $ty::new_unchecked(&self.0) }
            }

            /// Returns this lexical form as a string slice.
            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// Returns this lexical form as a byte slice.
            pub fn as_bytes(&self) -> &[u8] {
                self.0.as_bytes()
            }

            /// Consumes this lexical form, returning the underlying string.
            pub fn into_string(self) -> String {
                self.0
            }

            /// Consumes this lexical form, returning the underlying bytes.
            pub fn into_bytes(self) -> Vec<u8> {
                self.0.into_bytes()
            }
        }

        impl ::core::ops::Deref for $buf {
            type Target = $ty;

            fn deref(&self) -> &$ty {
                self.$as_ref()
            }
        }

        impl ::core::borrow::Borrow<$ty> for $buf {
            fn borrow(&self) -> &$ty {
                self.$as_ref()
            }
        }

        impl ::core::borrow::Borrow<str> for $buf {
            fn borrow(&self) -> &str {
                &self.0
            }
        }

        impl AsRef<$ty> for $buf {
            fn as_ref(&self) -> &$ty {
                self.$as_ref()
            }
        }

        impl AsRef<str> for $buf {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl AsRef<[u8]> for $buf {
            fn as_ref(&self) -> &[u8] {
                self.0.as_bytes()
            }
        }

        impl<'a> From<&'a $buf> for &'a $ty {
            fn from(value: &'a $buf) -> Self {
                value.$as_ref()
            }
        }

        impl TryFrom<String> for $buf {
            type Error = $error;

            fn try_from(input: String) -> Result<Self, $error> {
                Self::new(input)
            }
        }

        impl From<$buf> for String {
            fn from(value: $buf) -> String {
                value.0
            }
        }

        impl ::core::str::FromStr for $buf {
            type Err = $error;

            fn from_str(s: &str) -> Result<Self, $error> {
                Self::new(s.to_owned())
            }
        }

        impl ::core::fmt::Display for $buf {
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(self.$as_ref(), f)
            }
        }

        impl ::core::fmt::Debug for $buf {
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                ::core::fmt::Debug::fmt(self.$as_ref(), f)
            }
        }

        impl PartialEq for $buf {
            fn eq(&self, other: &Self) -> bool {
                self.$as_ref() == other.$as_ref()
            }
        }

        impl PartialEq<$ty> for $buf {
            fn eq(&self, other: &$ty) -> bool {
                self.$as_ref() == other
            }
        }

        impl<'a> PartialEq<&'a $ty> for $buf {
            fn eq(&self, other: &&'a $ty) -> bool {
                self.$as_ref() == *other
            }
        }

        impl PartialEq<$buf> for $ty {
            fn eq(&self, other: &$buf) -> bool {
                self == other.$as_ref()
            }
        }

        impl Eq for $buf {}

        impl PartialOrd for $buf {
            fn partial_cmp(&self, other: &Self) -> Option<::core::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        impl PartialOrd<$ty> for $buf {
            fn partial_cmp(&self, other: &$ty) -> Option<::core::cmp::Ordering> {
                self.$as_ref().partial_cmp(other)
            }
        }

        impl<'a> PartialOrd<&'a $ty> for $buf {
            fn partial_cmp(&self, other: &&'a $ty) -> Option<::core::cmp::Ordering> {
                self.$as_ref().partial_cmp(*other)
            }
        }

        impl Ord for $buf {
            fn cmp(&self, other: &Self) -> ::core::cmp::Ordering {
                self.$as_ref().cmp(other.$as_ref())
            }
        }

        impl ::core::hash::Hash for $buf {
            fn hash<H: ::core::hash::Hasher>(&self, state: &mut H) {
                self.$as_ref().hash(state)
            }
        }

        $($(
            impl $ty {
                #[doc = concat!("Borrows this lexical form as a [`", stringify!($parent), "`], the lexical form it restricts.")]
                pub fn $as_parent(&self) -> &$parent {
                    self.into()
                }
            }

            impl<'a> From<&'a $ty> for &'a $parent {
                fn from(value: &'a $ty) -> Self {
                    // SAFETY: the lexical space of `$ty` is a subset of that of `$parent`.
                    unsafe { <$parent>::new_unchecked(&value.0) }
                }
            }

            impl<'a> TryFrom<&'a $parent> for &'a $ty {
                type Error = $error<&'a $parent>;

                fn try_from(value: &'a $parent) -> Result<Self, Self::Error> {
                    <$ty>::new(value)
                }
            }

            impl TryFrom<$parent_buf> for $buf {
                type Error = $error<$parent_buf>;

                fn try_from(value: $parent_buf) -> Result<Self, Self::Error> {
                    if ($validate)(value.as_str()) {
                        Ok(Self(value.into_string()))
                    } else {
                        Err($error(value))
                    }
                }
            }

            impl AsRef<$parent> for $ty {
                fn as_ref(&self) -> &$parent {
                    self.into()
                }
            }

            impl AsRef<$parent> for $buf {
                fn as_ref(&self) -> &$parent {
                    self.$as_ref().into()
                }
            }

            impl PartialEq<$parent> for $ty {
                fn eq(&self, other: &$parent) -> bool {
                    self.$as_parent() == other
                }
            }
        )*)?
    };
}

pub(crate) use str_newtype;

/// Implements `PartialEq`, `Eq`, `Hash` and `PartialOrd` for a date/time
/// value type, as those of the [`DateTime`](crate::DateTime) its
/// `on_timeline` method returns (see [`on_timeline`](crate::on_timeline)).
///
/// `Ord` is left out: XSD 1.1 orders date/time values only partially, as a
/// value without timezone is incomparable with the timezoned values within 14
/// hours of it.
macro_rules! timeline_order {
    ($ty:ty) => {
        impl PartialEq for $ty {
            fn eq(&self, other: &Self) -> bool {
                self.on_timeline() == other.on_timeline()
            }
        }

        impl Eq for $ty {}

        impl ::core::hash::Hash for $ty {
            fn hash<H: ::core::hash::Hasher>(&self, state: &mut H) {
                ::core::hash::Hash::hash(&self.on_timeline(), state)
            }
        }

        impl PartialOrd for $ty {
            fn partial_cmp(&self, other: &Self) -> Option<::core::cmp::Ordering> {
                self.on_timeline().partial_cmp(&other.on_timeline())
            }
        }
    };
}

pub(crate) use timeline_order;
