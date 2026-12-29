"""elementpath: tests of its datatypes, of the constructor functions of XPath and of the translation of XSD patterns."""

import ast
import re
import typing
import xml.etree.ElementTree as ElementTree

import elementpath_expressions
import patterns
from python_tests import Value, Walker
from vectors import Unreadable, normalized

DATES = {
    "DateTime": "dateTime", "DateTimeStamp": "dateTimeStamp", "Date": "date", "Time": "time", "GregorianDay": "gDay", "GregorianMonth": "gMonth",
    "GregorianMonthDay": "gMonthDay", "GregorianYear": "gYear", "GregorianYearMonth": "gYearMonth", "Duration": "duration",
    "YearMonthDuration": "yearMonthDuration", "DayTimeDuration": "dayTimeDuration",
}  # fmt: skip
CLASSES = {
    "Float": "float", "HexBinary": "hexBinary", "Base64Binary": "base64Binary", "AnyURI": "anyURI", "DecimalProxy": "decimal", "DoubleProxy": "double",
    "NormalizedString": "normalizedString", "XsdToken": "token", "Language": "language", "Name": "Name", "NCName": "NCName", "Id": "ID",
    "Idref": "IDREF", "Entity": "ENTITY", "NMToken": "NMTOKEN", "Integer": "integer", "Byte": "byte", "Int": "int",
}  # fmt: skip
# `BooleanProxy` takes a text as a condition, which is true for every text that is not empty.
VALIDATED = CLASSES | {"BooleanProxy": "boolean", "StringProxy": "string"}
READER = re.compile(r"(?:datatypes\.)?(\w+?)(10)?(?:\.(\w+))?")
CONSTRUCTOR = re.compile(r"""\s*xs:(\w+)\(\s*(?:"([^"]*)"|'([^']*)')\s*\)\s*""")


def constructor(expression):
    """The datatype and the literal of a constructor function with a string as its argument."""
    match = CONSTRUCTOR.fullmatch(expression)
    if not match:
        return None
    literal = match.group(2) if match.group(2) is not None else match.group(3)
    return match.group(1), normalized(match.group(1), literal)


def datatype_of(path):
    """The datatype that a class reads, when it is called itself or through one of its methods."""
    name, _, method = READER.fullmatch(path).groups() if READER.fullmatch(path) else (None, None, None)
    tables = {None: CLASSES, "make": CLASSES, "fromstring": DATES, "validate": VALIDATED, "is_valid": VALIDATED}
    return tables.get(method, {}).get(name)


class DatatypeWalker(Walker):
    """A second argument is an implicit time zone, which makes another value of the literal, or the edition of XSD."""

    silent = (
        (r"UntypedAtomic|get_atomic_sequence|assertEqual\(value, ", "about the class for untypedAtomic, which is no built-in datatype"),
        (r"\bTimezone\b|\btz\b", "about the class for a time zone, which is no datatype"),
        (r"\bQName\(|\bqname\d?\b|\bnotation\b", "about names that are made from a namespace and a local name"),
        (r"NumericProxy|ArithmeticProxy|get_double|AnotherAtomicType|builtin_\w+_types", "about a class or a function that stands for no single datatype"),
        (r"\) [-+*/%] |[\d'] [-+*/%] \w+\(|\bdelta2 \+|\babs\(", "asks for the result of an operation on values"),
        (r"delta[12]?\b|_dt\b|_year\b|fromdatetime|dt1, dt2|tzname|isocalendar|\.(months|seconds|bce|encoder)\b", "asks for a part of a value or for another form of it"),
        (r"\b(Duration|\w*DateTime(10)?|\w*Date|Time|Gregorian\w+)\((-?\d|\w+=)|\bstr\(dt\)", "about a value that is made from numbers"),
        (r"math\.nan|float\('nan'\)|\buri\b|BooleanProxy\(|Language\(10\)|operator\.", "compares a value with one of Python, or takes one"),
    )

    def edition_of(self, path):
        return "1.0" if READER.fullmatch(path).group(2) else None

    def read(self, node, names, function=None, arguments=None):
        given = node.args if arguments is None else arguments
        options = {keyword.arg: getattr(keyword.value, "value", None) for keyword in getattr(node, "keywords", [])}
        if len(given) > 1 or options.keys() - {"xsd_version", "ordered"}:
            return None
        value = super().read(node, names, function, arguments)
        return value._replace(edition=options["xsd_version"]) if value and "xsd_version" in options else value

    def value(self, node, names):
        if isinstance(node, ast.Attribute) and node.attr == "text" and ast.unparse(node.value).startswith("ElementTree.XML("):
            return ElementTree.fromstring(self.value(node.value.args[0], names)).text
        return super().value(node, names)

    def compare(self, node, kind, sides, names):
        """`str` gives the canonical representation."""
        written, text = sides[0], self.value(sides[1], names)
        value = self.value(written.args[0], names) if isinstance(written, ast.Call) and ast.unparse(written.func) == "str" else None
        if isinstance(value, Value) and isinstance(text, str) and kind == "equal":
            action = lambda test: self.reading.literal(test, value.datatype, value.literal, canonical=text, edition=value.edition)  # noqa: E731
            self.note(node.lineno, action)
        else:
            super().compare(node, kind, sides, names)


class ConstructorWalker(Walker):
    """`check_value` and `wrong_value` take an expression. Only a constructor with a literal says something about one."""

    checks = ("assert", "check_value", "wrong_")
    silent = (
        (r"\.wrong_(type|syntax|name)\(", "refused for the call and not for its literal"),
        (r"\.(check_value|wrong_value)\(", "an expression that is more than a constructor with a string"),
        (r"", "about the parser of expressions"),
    )

    def expression(self, node, names, fails):
        call = getattr(getattr(node, "func", None), "attr", None)
        if call in ("check_value", "wrong_value") and node.args:
            expression = self.value(node.args[0], names)
            found = constructor(expression) if isinstance(expression, str) else None
            if found:
                refused = call == "wrong_value" or any(getattr(part, "id", "").endswith("Error") for part in node.args)
                self.note(node.lineno, lambda test: self.reading.literal(test, *found, not refused))


class Matcher(typing.NamedTuple):
    """A translated pattern, as the definition with the same expression, or the reason why there is none."""

    definition: dict | None
    reason: str


class PatternWalker(Walker):
    """The patterns that are translated by the rules of XSD, without the additions of XPath, and the texts they match."""

    silent = (
        (r"\bsubset\b|UnicodeSubset|code_point|iterparse_character_subset|\bs\d\b", "about the class for a set of characters"),
        (r"char_class|CharacterClass", "about the class for a character class"),
        (r"unicode|unidata_version|cps_of_categories|base_sets|CATEGORIES|expected_cps|version_info|\bncp\b|False, 'Wrong category", "about the tables of Unicode characters"),
        (r"\bregex\b|translate_pattern", "about the text that a pattern is translated to"),
    )

    def pattern(self, node, names):
        """The definition that a call of `translate_pattern` stands for."""
        options = {keyword.arg: getattr(keyword.value, "value", None) for keyword in node.keywords}
        pattern = self.value((node.args or [option.value for option in node.keywords if option.arg == "pattern"])[0], names)
        if not isinstance(pattern, str) or "flags" in options:
            raise Unreadable("no fixed pattern, or one with flags")
        if options.get("anchors") is not False and not patterns.is_plain(pattern):
            pattern = patterns.whole(pattern)
        return {"base": "string", "facets": [["pattern", pattern]]}, pattern, options.get("xsd_version", "1.0")

    def expression(self, node, names, fails):
        refused = ast.unparse(node).startswith("self.assertRaises(RegexError, translate_pattern, ")
        if refused or fails and self.is_translation(node):
            # Whatever the larger language of XPath refuses is no regular expression of XSD either.
            definition = {"base": "string", "facets": [["pattern", self.value(node.args[2 if refused else 0], names)]]}
            self.note(node.lineno, lambda test: self.reading.definition(test, definition, False, "1.0"))
            return
        for call in filter(self.is_translation, ast.walk(node)):
            def note(test, call=call):
                definition, pattern, edition = self.pattern(call, names)
                patterns.check(pattern)
                self.reading.definition(test, definition, True, edition)

            self.note(node.lineno, note)
        super().expression(node, names, fails)

    def is_translation(self, node):
        return isinstance(node, ast.Call) and ast.unparse(node.func) == "translate_pattern"

    def value(self, node, names):
        called = ast.unparse(node.func) if isinstance(node, ast.Call) else None
        if called == "translate_pattern":
            try:
                definition, pattern, _ = self.pattern(node, names)
                patterns.check(pattern)
                anchors = any(keyword.arg == "anchors" for keyword in node.keywords) or not patterns.is_plain(self.value(node.args[0], names))
                return Matcher(definition, "") if anchors else Matcher(None, "a pattern that matches a part of the text")
            except Unreadable as reason:
                return Matcher(None, str(reason))
        if called == "re.compile":
            return self.value(node.args[0], names)
        return super().value(node, names)

    def searched(self, node, names):
        """The definition and the text of a call such as `pattern.search('text')`, or None."""
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and node.func.attr in ("search", "match"):
            matcher, text = self.value(node.func.value, names), self.value(node.args[0], names)
            return (matcher, text) if isinstance(matcher, Matcher) and isinstance(text, str) else None
        return None

    def calls(self, node, names, fails):
        name = node.func.attr if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) else None
        found, matches = None, name != "assertIsNone"
        if name in ("assertIsNone", "assertIsNotNone"):
            found = self.searched(node.args[0], names)
        elif name == "assertEqual" and ast.unparse(node.args[0]).endswith(".group(0)"):
            found = self.searched(node.args[0].func.value, names)
            if found and found[1] != self.value(node.args[1], names):
                found = Matcher(None, "a pattern that matches a part of the text"), found[1]
        if not found:
            super().calls(node, names, fails)
            return
        (definition, reason), text = found
        def note(test):
            if definition is None:
                raise Unreadable(reason)
            self.reading.literal(test, "string", text, matches, definition=definition)

        self.note(node.lineno, note)


def read(directory, reading):
    # The classes strip a text before they read it.
    tests = directory / "tests"
    DatatypeWalker(tests / "test_datatypes.py", reading, datatype_of, predicates=(".is_valid",), prepare=normalized).run()
    elementpath_expressions.read(directory, reading)
    ConstructorWalker(tests / "test_xpath2_constructors.py", reading, lambda path: None).run()
    PatternWalker(tests / "test_regex.py", reading, lambda path: None).run()
