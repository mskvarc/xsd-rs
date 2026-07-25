use std::{fmt::Write as _, fs, path::PathBuf};

struct Datatype {
    name: &'static str,
    owned_name: &'static str,
    ref_name: &'static str,
    iri: &'static str,
    copy: bool,
    subclasses: Vec<Datatype>,
}

impl Datatype {
    fn simple(name: &'static str, iri: &'static str, copy: bool, subclasses: Vec<Datatype>) -> Self {
        Self {
            name,
            owned_name: name,
            ref_name: name,
            iri,
            copy,
            subclasses,
        }
    }

    fn named(variant: &'static str, owned: &'static str, ref_name: Option<&'static str>, iri: &'static str, copy: bool, subclasses: Vec<Datatype>) -> Self {
        Self {
            name: variant,
            owned_name: owned,
            ref_name: ref_name.unwrap_or(variant),
            iri,
            copy,
            subclasses,
        }
    }

    fn is_copy(&self) -> bool {
        self.copy
    }

    fn each_subtype(&self, f: &mut dyn FnMut(&Datatype)) {
        f(self);
        for c in &self.subclasses {
            c.each_subtype(f);
        }
    }

    fn any_subtype(&self, f: &dyn Fn(&Datatype) -> bool) -> bool {
        f(self) || self.subclasses.iter().any(|c| c.any_subtype(f))
    }

    fn generate_value_variants(&self, out: &mut String) {
        self.each_subtype(&mut |t| {
            let _ = writeln!(out, "\t/// An `xsd:{}` value.", xsd_name(t.iri));
            let _ = writeln!(out, "\t{}({}),", t.name, t.owned_name);
        });
    }

    fn generate_value_ref_variants(&self, out: &mut String) {
        self.each_subtype(&mut |t| {
            let _ = writeln!(out, "\t/// A borrowed `xsd:{}` value.", xsd_name(t.iri));
            if t.is_copy() {
                let _ = writeln!(out, "\t{}({}),", t.name, t.ref_name);
            } else {
                let _ = writeln!(out, "\t{}(&'a {}),", t.name, t.ref_name);
            }
        });
    }

    fn generate_value_variants_as_ref(&self, out: &mut String, ref_ty: &str) {
        self.each_subtype(&mut |t| {
            if t.is_copy() {
                let _ = writeln!(out, "\t\t\tSelf::{}(value) => {}::{}(*value),", t.name, ref_ty, t.name);
            } else {
                let _ = writeln!(out, "\t\t\tSelf::{}(value) => {}::{}(value),", t.name, ref_ty, t.name);
            }
        });
    }

    fn generate_value_ref_variants_to_owned(&self, out: &mut String, ty: &str) {
        self.each_subtype(&mut |t| {
            if t.is_copy() {
                let _ = writeln!(out, "\t\t\tSelf::{}(value) => {}::{}(value),", t.name, ty, t.name);
            } else {
                let _ = writeln!(out, "\t\t\tSelf::{}(value) => {}::{}(value.to_owned()),", t.name, ty, t.name);
            }
        });
    }

    fn generate_datatype_cases(&self, out: &mut String, f: &dyn Fn(Option<&str>) -> String) {
        if self.subclasses.is_empty() {
            let _ = writeln!(out, "\t\t\tSelf::{}(_) => {},", self.name, f(None));
        } else {
            let inner = format!("{}Datatype::{}", self.name, self.name);
            let _ = writeln!(out, "\t\t\tSelf::{}(_) => {},", self.name, f(Some(&inner)));
            let parent_name = self.name;
            for c in &self.subclasses {
                let child_name = c.name;
                let new_f = |v: Option<&str>| -> String {
                    let s = variant(&format!("{}Datatype::{}", parent_name, child_name), v);
                    f(Some(&s))
                };
                c.generate_datatype_cases(out, &new_f);
            }
        }
    }

    fn generate_fmt(&self, out: &mut String) {
        self.each_subtype(&mut |t| {
            let _ = writeln!(out, "Self::{}(v) => v.fmt(f),", t.name);
        });
    }

    fn generate_into_datatype(&self, out: &mut String, t: &str, f: &dyn Fn(&str) -> String) {
        let _ = writeln!(out, "impl From<{}Datatype> for {} {{", self.name, t);
        let _ = writeln!(out, "\tfn from(value: {}Datatype) -> Self {{", self.name);
        let _ = writeln!(out, "\t\t{}", f("value"));
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "}}");

        let parent_name = self.name;
        for c in &self.subclasses {
            if !c.subclasses.is_empty() {
                let child_name = c.name;
                let new_f = |value: &str| -> String { f(&format!("{}Datatype::{}({})", parent_name, child_name, value)) };
                c.generate_into_datatype(out, t, &new_f);
            }
        }
    }

    fn generate_try_from_datatype(&self, out: &mut String, d: &str, f: &dyn Fn(&str, &str) -> String) {
        let _ = writeln!(out, "impl TryFrom<{}> for {}Datatype {{", d, self.name);
        let _ = writeln!(out, "\ttype Error = {};", d);
        let _ = writeln!(out, "\tfn try_from(value: {}) -> Result<Self, {}> {{", d, d);
        let _ = writeln!(out, "\t\tmatch value {{");
        let _ = writeln!(out, "\t\t\t{} => Ok(value),", f(self.name, "value"));
        let _ = writeln!(out, "\t\t\tother => Err(other)");
        let _ = writeln!(out, "\t\t}}");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "}}");

        let parent_name = self.name;
        for c in &self.subclasses {
            if !c.subclasses.is_empty() {
                let new_f = |v: &str, p: &str| -> String { f(parent_name, &format!("{}Datatype::{}({})", parent_name, v, p)) };
                c.generate_try_from_datatype(out, d, &new_f);
            }
        }
    }

    fn generate_into_value(&self, out: &mut String, t: &str) {
        let _ = writeln!(out, "impl From<{}Value> for {} {{", self.name, t);
        let _ = writeln!(out, "\tfn from(value: {}Value) -> Self {{", self.name);
        let _ = writeln!(out, "\t\tmatch value {{");
        let parent_name = self.name;
        self.each_subtype(&mut |st| {
            let _ = writeln!(out, "{}Value::{}(value) => Self::{}(value),", parent_name, st.name, st.name);
        });
        let _ = writeln!(out, "\t\t}}");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "}}");

        for c in &self.subclasses {
            if !c.subclasses.is_empty() {
                c.generate_into_value(out, t);
            }
        }
    }

    fn generate_into_value_ref(&self, out: &mut String, t: &str) {
        if self.any_subtype(&|st| !st.is_copy()) {
            let _ = writeln!(out, "impl<'a> From<{}ValueRef<'a>> for {}<'a> {{", self.name, t);
            let _ = writeln!(out, "\tfn from(value: {}ValueRef<'a>) -> Self {{", self.name);
            let _ = writeln!(out, "\t\tmatch value {{");
            let parent_name = self.name;
            self.each_subtype(&mut |st| {
                let _ = writeln!(out, "{}ValueRef::{}(value) => Self::{}(value),", parent_name, st.name, st.name);
            });
            let _ = writeln!(out, "\t\t}}");
            let _ = writeln!(out, "\t}}");
            let _ = writeln!(out, "}}");

            for c in &self.subclasses {
                if !c.subclasses.is_empty() {
                    c.generate_into_value_ref(out, t);
                }
            }
        }
    }

    fn generate_try_from_value(&self, out: &mut String, v: &str) {
        let _ = writeln!(out, "impl TryFrom<{}> for {}Value {{", v, self.name);
        let _ = writeln!(out, "\ttype Error = {};", v);
        let _ = writeln!(out, "\tfn try_from(value: {}) -> Result<Self, {}> {{", v, v);
        let _ = writeln!(out, "\t\tmatch value {{");
        self.each_subtype(&mut |st| {
            let _ = writeln!(out, "\t\t\t{}::{}(value) => Ok(Self::{}(value)),", v, st.name, st.name);
        });
        let _ = writeln!(out, "\t\t\tother => Err(other)");
        let _ = writeln!(out, "\t\t}}");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "}}");

        for c in &self.subclasses {
            if !c.subclasses.is_empty() {
                c.generate_try_from_value(out, v);
            }
        }
    }

    fn generate_try_from_value_ref(&self, out: &mut String, v: &str) {
        if self.any_subtype(&|st| !st.is_copy()) {
            let _ = writeln!(out, "impl<'a> TryFrom<{}<'a>> for {}ValueRef<'a> {{", v, self.name);
            let _ = writeln!(out, "\ttype Error = {}<'a>;", v);
            let _ = writeln!(out, "\tfn try_from(value: {}<'a>) -> Result<Self, {}<'a>> {{", v, v);
            let _ = writeln!(out, "\t\tmatch value {{");
            self.each_subtype(&mut |st| {
                let _ = writeln!(out, "\t\t\t{}::{}(value) => Ok(Self::{}(value)),", v, st.name, st.name);
            });
            let _ = writeln!(out, "\t\t\tother => Err(other)");
            let _ = writeln!(out, "\t\t}}");
            let _ = writeln!(out, "\t}}");
            let _ = writeln!(out, "}}");

            for c in &self.subclasses {
                if !c.subclasses.is_empty() {
                    c.generate_try_from_value_ref(out, v);
                }
            }
        }
    }

    fn generate_datatype_enum(&self, out: &mut String) {
        let _ = writeln!(out, "/// [`{}`] datatype variants.", self.ref_name);
        let _ = writeln!(out, "#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]");
        let _ = writeln!(out, "pub enum {}Datatype {{", self.name);

        let _ = writeln!(out, "\t/// The `xsd:{}` datatype itself.", xsd_name(self.iri));
        let _ = writeln!(out, "\t{},", self.name);

        for c in &self.subclasses {
            if c.subclasses.is_empty() {
                let _ = writeln!(out, "\t/// The `xsd:{}` datatype.", xsd_name(c.iri));
                let _ = writeln!(out, "\t{},", c.name);
            } else {
                let _ = writeln!(out, "\t/// The `xsd:{}` datatype or one of its derived types.", xsd_name(c.iri));
                let _ = writeln!(out, "\t{}({}Datatype),", c.name, c.name);
            }
        }

        let _ = writeln!(out, "}}");

        let _ = writeln!(out, "impl {}Datatype {{", self.name);
        let _ = writeln!(
            out,
            "\t/// Returns the datatype identified by `iri`, if it is `xsd:{}` or one of its derived types.",
            xsd_name(self.iri)
        );
        let _ = writeln!(out, "\tpub fn from_iri(iri: &Iri<&str>) -> Option<Self> {{");
        let _ = writeln!(out, "\t\tif *iri == {} {{", self.iri);
        let _ = writeln!(out, "\t\t\treturn Some(Self::{})", self.name);
        let _ = writeln!(out, "\t\t}}");
        for c in &self.subclasses {
            if c.subclasses.is_empty() {
                let _ = writeln!(out, "\t\tif *iri == {} {{", c.iri);
                let _ = writeln!(out, "\t\t\treturn Some(Self::{})", c.name);
                let _ = writeln!(out, "\t\t}}");
            } else {
                let _ = writeln!(out, "\t\tif let Some(t) = {}Datatype::from_iri(iri) {{", c.name);
                let _ = writeln!(out, "\t\t\treturn Some(Self::{}(t))", c.name);
                let _ = writeln!(out, "\t\t}}");
            }
        }
        let _ = writeln!(out, "\t\tNone");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "\t/// Returns the IRI of this datatype.");
        let _ = writeln!(out, "\tpub fn iri(&self) -> Iri<&'static str> {{");
        let _ = writeln!(out, "\t\tmatch self {{");
        let _ = writeln!(out, "\t\t\tSelf::{} => {},", self.name, self.iri);
        for c in &self.subclasses {
            if c.subclasses.is_empty() {
                let _ = writeln!(out, "\t\t\tSelf::{} => {},", c.name, c.iri);
            } else {
                let _ = writeln!(out, "\t\t\tSelf::{}(t) => t.iri(),", c.name);
            }
        }
        let _ = writeln!(out, "\t\t}}");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "\t/// Parses `value` in the lexical space of this datatype.");
        let _ = writeln!(out, "\t///");
        let _ = writeln!(out, "\t/// Returns [`ParseError`] if `value` is not in the lexical space.");
        let _ = writeln!(out, "\tpub fn parse(&self, value: &str) -> Result<{}Value, ParseError> {{", self.name);
        let _ = writeln!(out, "\t\tmatch self {{");
        let _ = writeln!(
            out,
            "\t\t\tSelf::{} => ParseXsd::parse_xsd(value).map({}Value::{}).map_err(|_| ParseError),",
            self.name, self.name, self.name
        );
        for c in &self.subclasses {
            if c.subclasses.is_empty() {
                let _ = writeln!(
                    out,
                    "\t\t\tSelf::{} => ParseXsd::parse_xsd(value).map({}Value::{}).map_err(|_| ParseError),",
                    c.name, self.name, c.name
                );
            } else {
                let _ = writeln!(out, "\t\t\tSelf::{}(t) => t.parse(value).map(Into::into),", c.name);
            }
        }
        let _ = writeln!(out, "\t\t}}");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "}}");

        let parent_name = self.name;
        for c in &self.subclasses {
            if !c.subclasses.is_empty() {
                let child_name = c.name;
                let into_f = move |value: &str| format!("Self::{}({})", child_name, value);
                c.generate_into_datatype(out, &format!("{}Datatype", parent_name), &into_f);
                let try_from_f = move |v: &str, p: &str| format!("{}Datatype::{}({})", parent_name, v, p);
                c.generate_try_from_datatype(out, &format!("{}Datatype", parent_name), &try_from_f);
            }
        }
    }

    fn generate_value_enum(&self, out: &mut String) {
        let _ = writeln!(out, "/// Any specialized [`{}`] value.", self.ref_name);
        let _ = writeln!(out, "#[derive(Debug, Clone)]");
        let _ = writeln!(out, "pub enum {}Value {{", self.name);
        self.generate_value_variants(out);
        let _ = writeln!(out, "}}");

        let _ = writeln!(out, "impl {}Value {{", self.name);
        let _ = writeln!(out, "\t/// Returns the datatype of this value.");
        let _ = writeln!(out, "\tpub fn datatype(&self) -> {}Datatype {{", self.name);
        let _ = writeln!(out, "\t\tmatch self {{");
        let _ = writeln!(out, "\t\t\tSelf::{}(_) => {}Datatype::{},", self.name, self.name, self.name);
        let parent_name = self.name;
        for c in &self.subclasses {
            let child_name = c.name;
            let f = move |t: Option<&str>| variant(&format!("{}Datatype::{}", parent_name, child_name), t);
            c.generate_datatype_cases(out, &f);
        }
        let _ = writeln!(out, "\t\t}}");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "}}");

        let _ = writeln!(out, "impl XsdValue for {}Value {{", self.name);
        let _ = writeln!(out, "\tfn datatype(&self) -> Datatype {{");
        let _ = writeln!(out, "\t\tself.datatype().into()");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "}}");

        let _ = writeln!(out, "impl fmt::Display for {}Value {{", self.name);
        let _ = writeln!(out, "\tfn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {{");
        let _ = writeln!(out, "\t\tmatch self {{");
        self.generate_fmt(out);
        let _ = writeln!(out, "\t\t}}");
        let _ = writeln!(out, "\t}}");
        let _ = writeln!(out, "}}");

        for c in &self.subclasses {
            if !c.subclasses.is_empty() {
                c.generate_into_value(out, &format!("{}Value", self.name));
                c.generate_try_from_value(out, &format!("{}Value", self.name));
                c.generate_datatype_enum(out);
            }
        }

        if self.any_subtype(&|c| !c.is_copy()) {
            let _ = writeln!(out, "/// Any specialized [`{}`] value reference.", self.ref_name);
            let _ = writeln!(out, "#[derive(Debug, Clone, Copy)]");
            let _ = writeln!(out, "pub enum {}ValueRef<'a> {{", self.name);
            self.generate_value_ref_variants(out);
            let _ = writeln!(out, "}}");

            let _ = writeln!(out, "impl {}Value {{", self.name);
            let _ = writeln!(out, "\t/// Borrows this value.");
            let _ = writeln!(out, "\tpub fn as_ref(&self) -> {}ValueRef<'_> {{", self.name);
            let _ = writeln!(out, "\t\tmatch self {{");
            self.generate_value_variants_as_ref(out, &format!("{}ValueRef", self.name));
            let _ = writeln!(out, "\t\t}}");
            let _ = writeln!(out, "\t}}");
            let _ = writeln!(out, "}}");

            let _ = writeln!(out, "impl<'a> {}ValueRef<'a> {{", self.name);
            let _ = writeln!(out, "\t/// Returns the datatype of this value.");
            let _ = writeln!(out, "\tpub fn datatype(&self) -> {}Datatype {{", self.name);
            let _ = writeln!(out, "\t\tmatch self {{");
            let _ = writeln!(out, "\t\t\tSelf::{}(_) => {}Datatype::{},", self.name, self.name, self.name);
            let parent_name = self.name;
            for c in &self.subclasses {
                let child_name = c.name;
                let f = move |t: Option<&str>| variant(&format!("{}Datatype::{}", parent_name, child_name), t);
                c.generate_datatype_cases(out, &f);
            }
            let _ = writeln!(out, "\t\t}}");
            let _ = writeln!(out, "\t}}");
            let _ = writeln!(out, "\t/// Clones this borrowed value into an owned one.");
            let _ = writeln!(out, "\tpub fn cloned(&self) -> {}Value {{", self.name);
            let _ = writeln!(out, "\t\tmatch *self {{");
            self.generate_value_ref_variants_to_owned(out, &format!("{}Value", self.name));
            let _ = writeln!(out, "\t\t}}");
            let _ = writeln!(out, "\t}}");
            let _ = writeln!(out, "}}");

            let _ = writeln!(out, "impl<'a> XsdValue for {}ValueRef<'a> {{", self.name);
            let _ = writeln!(out, "\tfn datatype(&self) -> Datatype {{");
            let _ = writeln!(out, "\t\tself.datatype().into()");
            let _ = writeln!(out, "\t}}");
            let _ = writeln!(out, "}}");

            let _ = writeln!(out, "impl<'a> fmt::Display for {}ValueRef<'a> {{", self.name);
            let _ = writeln!(out, "\tfn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {{");
            let _ = writeln!(out, "\t\tmatch self {{");
            self.generate_fmt(out);
            let _ = writeln!(out, "\t\t}}");
            let _ = writeln!(out, "\t}}");
            let _ = writeln!(out, "}}");

            for c in &self.subclasses {
                if !c.subclasses.is_empty() {
                    c.generate_into_value_ref(out, &format!("{}ValueRef", self.name));
                    c.generate_try_from_value_ref(out, &format!("{}ValueRef", self.name));
                }
            }
        }

        for c in &self.subclasses {
            if !c.subclasses.is_empty() {
                c.generate_value_enum(out);
            }
        }
    }
}

/// Turns an IRI constant name into the XSD datatype name it denotes,
/// e.g. `XSD_NON_NEGATIVE_INTEGER` into `nonNegativeInteger`.
fn xsd_name(iri_const: &str) -> String {
    let mut out = String::new();
    for (i, word) in iri_const.trim_start_matches("XSD_").split('_').enumerate() {
        let mut chars = word.chars();
        match chars.next() {
            Some(first) if i == 0 => {
                out.extend(first.to_lowercase());
                out.push_str(&chars.as_str().to_lowercase());
            }
            Some(first) => {
                out.extend(first.to_uppercase());
                out.push_str(&chars.as_str().to_lowercase());
            }
            None => {}
        }
    }
    out
}

fn variant(name: &str, pattern: Option<&str>) -> String {
    match pattern {
        None => name.to_string(),
        Some(p) => format!("{}({})", name, p),
    }
}

fn generate_root_datatype_enum(out: &mut String, classes: &[Datatype]) {
    let _ = writeln!(out, "/// XSD datatype (primitive or not).");
    let _ = writeln!(out, "#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]");
    let _ = writeln!(out, "pub enum Datatype {{");

    for c in classes {
        if c.subclasses.is_empty() {
            let _ = writeln!(out, "\t/// The `xsd:{}` datatype.", xsd_name(c.iri));
            let _ = writeln!(out, "\t{},", c.name);
        } else {
            let _ = writeln!(out, "\t/// The `xsd:{}` datatype or one of its derived types.", xsd_name(c.iri));
            let _ = writeln!(out, "\t{}({}Datatype),", c.name, c.name);
        }
    }

    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "impl Datatype {{");
    let _ = writeln!(out, "\t/// Returns the XSD datatype identified by `iri`, if any.");
    let _ = writeln!(out, "\tpub fn from_iri(iri: &Iri<&str>) -> Option<Self> {{");
    for c in classes {
        if c.subclasses.is_empty() {
            let _ = writeln!(out, "\t\tif *iri == {} {{", c.iri);
            let _ = writeln!(out, "\t\t\treturn Some(Self::{})", c.name);
            let _ = writeln!(out, "\t\t}}");
        } else {
            let _ = writeln!(out, "\t\tif let Some(t) = {}Datatype::from_iri(iri) {{", c.name);
            let _ = writeln!(out, "\t\t\treturn Some(Self::{}(t))", c.name);
            let _ = writeln!(out, "\t\t}}");
        }
    }
    let _ = writeln!(out, "\t\tNone");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "\t/// Returns the IRI of this datatype.");
    let _ = writeln!(out, "\tpub fn iri(&self) -> Iri<&'static str> {{");
    let _ = writeln!(out, "\t\tmatch self {{");
    for c in classes {
        if c.subclasses.is_empty() {
            let _ = writeln!(out, "\t\t\tSelf::{} => {},", c.name, c.iri);
        } else {
            let _ = writeln!(out, "\t\t\tSelf::{}(t) => t.iri(),", c.name);
        }
    }
    let _ = writeln!(out, "\t\t}}");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "\t/// Parses `value` in the lexical space of this datatype.");
    let _ = writeln!(out, "\t///");
    let _ = writeln!(out, "\t/// Returns [`ParseError`] if `value` is not in the lexical space.");
    let _ = writeln!(out, "\tpub fn parse(&self, value: &str) -> Result<Value, ParseError> {{");
    let _ = writeln!(out, "\t\tmatch self {{");
    for c in classes {
        if c.subclasses.is_empty() {
            let _ = writeln!(
                out,
                "\t\t\tSelf::{} => ParseXsd::parse_xsd(value).map(Value::{}).map_err(|_| ParseError),",
                c.name, c.name
            );
        } else {
            let _ = writeln!(out, "\t\t\tSelf::{}(t) => t.parse(value).map(Into::into),", c.name);
        }
    }
    let _ = writeln!(out, "\t\t}}");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "}}");

    for c in classes {
        if !c.subclasses.is_empty() {
            c.generate_datatype_enum(out);
        }
    }
}

fn generate_root_value_enum(out: &mut String, classes: &[Datatype]) {
    let _ = writeln!(out, "/// Any XSD value.");
    let _ = writeln!(out, "#[derive(Debug, Clone)]");
    let _ = writeln!(out, "pub enum Value {{");
    for c in classes {
        c.generate_value_variants(out);
    }
    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "impl Value {{");
    let _ = writeln!(out, "\t/// Returns the datatype of this value.");
    let _ = writeln!(out, "\tpub fn datatype(&self) -> Datatype {{");
    let _ = writeln!(out, "\t\tmatch self {{");
    for c in classes {
        let cname = c.name;
        let f = move |t: Option<&str>| variant(&format!("Datatype::{}", cname), t);
        c.generate_datatype_cases(out, &f);
    }
    let _ = writeln!(out, "\t\t}}");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "impl XsdValue for Value {{");
    let _ = writeln!(out, "\tfn datatype(&self) -> Datatype {{");
    let _ = writeln!(out, "\t\tself.datatype()");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "impl fmt::Display for Value {{");
    let _ = writeln!(out, "\tfn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {{");
    let _ = writeln!(out, "\t\tmatch self {{");
    for c in classes {
        c.generate_fmt(out);
    }
    let _ = writeln!(out, "\t\t}}");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "/// Any XSD value reference.");
    let _ = writeln!(out, "#[derive(Debug, Clone, Copy)]");
    let _ = writeln!(out, "pub enum ValueRef<'a> {{");
    for c in classes {
        c.generate_value_ref_variants(out);
    }
    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "impl<'a> fmt::Display for ValueRef<'a> {{");
    let _ = writeln!(out, "\tfn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {{");
    let _ = writeln!(out, "\t\tmatch self {{");
    for c in classes {
        c.generate_fmt(out);
    }
    let _ = writeln!(out, "\t\t}}");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "impl Value {{");
    let _ = writeln!(out, "\t/// Borrows this value.");
    let _ = writeln!(out, "\tpub fn as_ref(&self) -> ValueRef<'_> {{");
    let _ = writeln!(out, "\t\tmatch self {{");
    for c in classes {
        c.generate_value_variants_as_ref(out, "ValueRef");
    }
    let _ = writeln!(out, "\t\t}}");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "impl<'a> ValueRef<'a> {{");
    let _ = writeln!(out, "\t/// Returns the datatype of this value.");
    let _ = writeln!(out, "\tpub fn datatype(&self) -> Datatype {{");
    let _ = writeln!(out, "\t\tmatch self {{");
    for c in classes {
        let cname = c.name;
        let f = move |t: Option<&str>| variant(&format!("Datatype::{}", cname), t);
        c.generate_datatype_cases(out, &f);
    }
    let _ = writeln!(out, "\t\t}}");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "\t/// Converts this borrowed value into an owned one.");
    let _ = writeln!(out, "\tpub fn into_owned(self) -> Value {{");
    let _ = writeln!(out, "\t\tmatch self {{");
    for c in classes {
        c.generate_value_ref_variants_to_owned(out, "Value");
    }
    let _ = writeln!(out, "\t\t}}");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "\t/// Clones this borrowed value into an owned one.");
    let _ = writeln!(out, "\tpub fn cloned(&self) -> Value {{");
    let _ = writeln!(out, "\t\tself.into_owned()");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "}}");

    let _ = writeln!(out, "impl<'a> XsdValue for ValueRef<'a> {{");
    let _ = writeln!(out, "\tfn datatype(&self) -> Datatype {{");
    let _ = writeln!(out, "\t\tself.datatype()");
    let _ = writeln!(out, "\t}}");
    let _ = writeln!(out, "}}");

    for c in classes {
        if !c.subclasses.is_empty() {
            let cname = c.name;
            let into_f = move |value: &str| format!("Self::{}({})", cname, value);
            c.generate_into_datatype(out, "Datatype", &into_f);
            let try_from_f = move |v: &str, p: &str| format!("Datatype::{}({})", v, p);
            c.generate_try_from_datatype(out, "Datatype", &try_from_f);
            c.generate_into_value(out, "Value");
            c.generate_try_from_value(out, "Value");
            c.generate_into_value_ref(out, "ValueRef");
            c.generate_try_from_value_ref(out, "ValueRef");
            c.generate_value_enum(out);
        }
    }
}

fn build_datatypes() -> Vec<Datatype> {
    vec![
        Datatype::simple("Boolean", "XSD_BOOLEAN", true, vec![]),
        Datatype::simple("Float", "XSD_FLOAT", true, vec![]),
        Datatype::simple("Double", "XSD_DOUBLE", true, vec![]),
        Datatype::simple(
            "Decimal",
            "XSD_DECIMAL",
            false,
            vec![Datatype::simple(
                "Integer",
                "XSD_INTEGER",
                false,
                vec![
                    Datatype::simple(
                        "NonPositiveInteger",
                        "XSD_NON_POSITIVE_INTEGER",
                        false,
                        vec![Datatype::simple("NegativeInteger", "XSD_NEGATIVE_INTEGER", false, vec![])],
                    ),
                    Datatype::simple(
                        "NonNegativeInteger",
                        "XSD_NON_NEGATIVE_INTEGER",
                        false,
                        vec![
                            Datatype::simple("PositiveInteger", "XSD_POSITIVE_INTEGER", false, vec![]),
                            Datatype::simple(
                                "UnsignedLong",
                                "XSD_UNSIGNED_LONG",
                                true,
                                vec![Datatype::simple(
                                    "UnsignedInt",
                                    "XSD_UNSIGNED_INT",
                                    true,
                                    vec![Datatype::simple(
                                        "UnsignedShort",
                                        "XSD_UNSIGNED_SHORT",
                                        true,
                                        vec![Datatype::simple("UnsignedByte", "XSD_UNSIGNED_BYTE", true, vec![])],
                                    )],
                                )],
                            ),
                        ],
                    ),
                    Datatype::simple(
                        "Long",
                        "XSD_LONG",
                        true,
                        vec![Datatype::simple(
                            "Int",
                            "XSD_INT",
                            true,
                            vec![Datatype::simple(
                                "Short",
                                "XSD_SHORT",
                                true,
                                vec![Datatype::simple("Byte", "XSD_BYTE", true, vec![])],
                            )],
                        )],
                    ),
                ],
            )],
        ),
        Datatype::named(
            "String",
            "String",
            Some("str"),
            "XSD_STRING",
            false,
            vec![Datatype::named(
                "NormalizedString",
                "NormalizedString",
                Some("NormalizedStr"),
                "XSD_NORMALIZED_STRING",
                false,
                vec![Datatype::named(
                    "Token",
                    "TokenBuf",
                    None,
                    "XSD_TOKEN",
                    false,
                    vec![
                        Datatype::named("Language", "LanguageBuf", None, "XSD_LANGUAGE", false, vec![]),
                        Datatype::named(
                            "Name",
                            "NameBuf",
                            None,
                            "XSD_NAME",
                            false,
                            vec![Datatype::named(
                                "NCName",
                                "NCNameBuf",
                                None,
                                "XSD_NC_NAME",
                                false,
                                vec![
                                    Datatype::named("Id", "IdBuf", None, "XSD_ID", false, vec![]),
                                    Datatype::named("IdRef", "IdRefBuf", None, "XSD_IDREF", false, vec![]),
                                ],
                            )],
                        ),
                        Datatype::named("NMToken", "NMTokenBuf", None, "XSD_NMTOKEN", false, vec![]),
                    ],
                )],
            )],
        ),
        Datatype::simple(
            "Duration",
            "XSD_DURATION",
            true,
            vec![
                Datatype::simple("DayTimeDuration", "XSD_DAY_TIME_DURATION", true, vec![]),
                Datatype::simple("YearMonthDuration", "XSD_YEAR_MONTH_DURATION", true, vec![]),
            ],
        ),
        Datatype::simple(
            "DateTime",
            "XSD_DATE_TIME",
            true,
            vec![Datatype::simple("DateTimeStamp", "XSD_DATE_TIME_STAMP", true, vec![])],
        ),
        Datatype::simple("Time", "XSD_TIME", true, vec![]),
        Datatype::simple("Date", "XSD_DATE", true, vec![]),
        Datatype::simple("GYearMonth", "XSD_G_YEAR_MONTH", true, vec![]),
        Datatype::simple("GYear", "XSD_G_YEAR", true, vec![]),
        Datatype::simple("GMonthDay", "XSD_G_MONTH_DAY", true, vec![]),
        Datatype::simple("GDay", "XSD_G_DAY", true, vec![]),
        Datatype::simple("GMonth", "XSD_G_MONTH", true, vec![]),
        Datatype::named("Base64Binary", "Base64BinaryBuf", None, "XSD_BASE64_BINARY", false, vec![]),
        Datatype::named("HexBinary", "HexBinaryBuf", None, "XSD_HEX_BINARY", false, vec![]),
        Datatype::named("AnyUri", "AnyUriBuf", None, "XSD_ANY_URI", false, vec![]),
        Datatype::named("QName", "QNameBuf", None, "XSD_Q_NAME", false, vec![]),
    ]
}

fn generate(datatypes: &[Datatype]) -> String {
    let mut out = String::new();

    let _ = writeln!(out, "use iri_rs::Iri;");
    let _ = writeln!(out, "use std::fmt;");
    let _ = writeln!(out, "use crate::{{");
    let _ = writeln!(out, "XsdValue,");
    let _ = writeln!(out, "ParseXsd,");
    for t in datatypes {
        t.each_subtype(&mut |t| {
            let _ = writeln!(&mut out, "{},", t.iri);
        });
    }
    let _ = writeln!(out, "}};");
    let _ = writeln!(out, "use super::{{");
    for t in datatypes {
        t.each_subtype(&mut |t| {
            if t.owned_name != "String" {
                let _ = writeln!(&mut out, "{},", t.owned_name);
                if t.ref_name != t.owned_name {
                    let _ = writeln!(&mut out, "{},", t.ref_name);
                }
            }
        });
    }
    let _ = writeln!(out, "}};");

    let _ = writeln!(out, "/// XSD value parse error.");
    let _ = writeln!(out, "#[derive(Debug, thiserror::Error)]");
    let _ = writeln!(out, "#[error(\"XSD value syntax error\")]");
    let _ = writeln!(out, "pub struct ParseError;");

    generate_root_datatype_enum(&mut out, datatypes);
    generate_root_value_enum(&mut out, datatypes);

    out
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let datatypes = build_datatypes();
    let content = generate(&datatypes);

    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR not set"));
    let dest = out_dir.join("types.rs");
    fs::write(&dest, content).expect("failed to write generated types.rs");
}
