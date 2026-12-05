/// Defines a validated string type.
///
/// Expands to an unsized `str` newtype, its owned `String` buffer, and the
/// error raised when a string fails `validate`, a `fn(&str) -> bool` that
/// decides membership in the type's lexical space. The newtype implements
/// [`Lexical`](crate::lexical::Lexical); every other trait, comparisons
/// included, is the caller's to derive or implement on it, and the buffer
/// delegates its own comparisons and hashing to the newtype.
macro_rules! str_newtype {
    {
        $(#[$ty_meta:meta])*
        pub struct $ty:ident(str);

        $(#[$buf_meta:meta])*
        pub struct $buf:ident(String);

        pub struct $error:ident;

        name: $name:literal,
        as_ref: $as_ref:ident,
        validate: $validate:expr $(,)?
    } => {
        $(#[$ty_meta])*
        #[repr(transparent)]
        pub struct $ty(str);

        #[doc = concat!("Error raised when a string is not a valid ", $name, ".")]
        #[derive(Debug)]
        pub struct $error<T = String>(pub T);

        impl<T: ::core::fmt::Display> ::core::fmt::Display for $error<T> {
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                write!(f, concat!("Invalid ", $name, " `{}`"), self.0)
            }
        }

        impl<T: ::core::fmt::Debug + ::core::fmt::Display> ::std::error::Error for $error<T> {}

        impl $ty {
            #[doc = concat!("Borrows `input` as a ", $name, ".")]
            ///
            #[doc = concat!("Returns [`", stringify!($error), "`] if `input` is not a valid ", $name, ".")]
            pub fn new<T: ?Sized + AsRef<str>>(input: &T) -> Result<&Self, $error<&T>> {
                let s = input.as_ref();
                if ($validate)(s) {
                    Ok(unsafe { Self::new_unchecked(s) })
                } else {
                    Err($error(input))
                }
            }

            #[doc = concat!("Borrows `input` as a ", $name, " without validation.")]
            ///
            /// # Safety
            ///
            #[doc = concat!("`input` must be a valid ", $name, ".")]
            pub const unsafe fn new_unchecked(input: &str) -> &Self {
                // SAFETY: `Self` is a `repr(transparent)` wrapper of `str`.
                unsafe { &*(input as *const str as *const Self) }
            }

            #[doc = concat!("Checks that the characters of `input` form a valid ", $name, ".")]
            pub fn validate(input: impl Iterator<Item = char>) -> bool {
                ($validate)(&input.collect::<String>())
            }

            /// Returns this value as a string slice.
            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// Returns this value as a byte slice.
            pub fn as_bytes(&self) -> &[u8] {
                self.0.as_bytes()
            }
        }

        impl $crate::lexical::Lexical for $ty {
            type Error = $error;

            fn parse(value: &str) -> Result<&Self, $error> {
                Self::new(value).map_err(|_| $error(value.to_owned()))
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
            #[doc = concat!("Creates a ", $name, " from `input`.")]
            ///
            #[doc = concat!("Returns [`", stringify!($error), "`] if `input` is not a valid ", $name, ".")]
            pub fn new(input: String) -> Result<Self, $error> {
                if ($validate)(&input) {
                    Ok(Self(input))
                } else {
                    Err($error(input))
                }
            }

            #[doc = concat!("Creates a ", $name, " from `input` without validation.")]
            ///
            /// # Safety
            ///
            #[doc = concat!("`input` must be a valid ", $name, ".")]
            pub const unsafe fn new_unchecked(input: String) -> Self {
                Self(input)
            }

            #[doc = concat!("Borrows this value as a [`", stringify!($ty), "`].")]
            pub fn $as_ref(&self) -> &$ty {
                unsafe { $ty::new_unchecked(&self.0) }
            }

            /// Returns this value as a string slice.
            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// Returns this value as a byte slice.
            pub fn as_bytes(&self) -> &[u8] {
                self.0.as_bytes()
            }

            /// Consumes this value, returning the underlying string.
            pub fn into_string(self) -> String {
                self.0
            }

            /// Consumes this value, returning the underlying bytes.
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
    };
}

pub(crate) use str_newtype;
