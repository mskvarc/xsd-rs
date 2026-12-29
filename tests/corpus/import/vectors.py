"""What a source says about literals, and how it is written down as test vectors.

A vector is one line of JSON with these keys. All but `tests` and one of `datatype` and `definition` may be missing.

datatype       the local name of a built-in datatype
definition     a user-defined datatype, as a base or members or an item type, with its facets
context        what is declared around the literal: the namespace names by prefix, the unparsed entities, and the notations,
               each as its namespace name, or null for none, and its local name; what is not mentioned is unknown
literal        the literal; without it the vector says whether the definition itself is valid, in the context if there is one
valid          whether the literal is in the lexical space, or whether the definition is valid
canonical      the canonical representation of the value
equal, unequal, identical, distinct, less, greater, incomparable
               the literals that the value equals or does not equal, is or is not identical to, is less than, is greater
               than or has no order with, by the datatype that they are read under
tests          the names of the tests that say so, by source

What a source says about an expression of XPath 2.0 is a line of a file of its own, with these keys.

expression     the expression, in whose scope are the prefixes that `src/xpath/tests/corpus.rs` lists
variables      the variables that it uses, each with an expression for its value
timezone       the implicit time zone, which is UTC when it is missing
base_uri       the base URI, which is absent when it is missing
result         the items of its value, each as a datatype and a literal, where `number` stands for a numeric datatype and `text`
               for `string`, `anyURI`, `untypedAtomic` or a datatype derived from them that the source does not name
error          instead of the result, the codes of which the evaluation has to end with one, or none if any error will do
tests          as above
"""

import collections
import json
import re

from examples import is_example, squeezed

DATATYPES = """
anySimpleType anyAtomicType string boolean decimal float double duration dateTime time date gYearMonth gYear gMonthDay
gDay gMonth hexBinary base64Binary anyURI QName NOTATION normalizedString token language NMTOKEN NMTOKENS Name NCName ID
IDREF IDREFS ENTITY ENTITIES integer nonPositiveInteger negativeInteger long int short byte nonNegativeInteger
unsignedLong unsignedInt unsignedShort unsignedByte positiveInteger yearMonthDuration dayTimeDuration dateTimeStamp
""".split()
# A mail address outside the domains that RFC 2606 sets aside for examples.
MAIL_ADDRESS = re.compile(r"[A-Za-z0-9._%+-]+@(?!example\.(?:org|com)\b)[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[a-z]{2,}")
# Why an expression is withheld that a source has from another place, or that stands there too.
COPIED = "also in a test suite or a document of W3C, whose licence for it is not clear"
XSD = "http://www.w3.org/2001/XMLSchema#"
DERIVED = {
    "string": "normalizedString token language NMTOKEN Name NCName ID IDREF ENTITY",
    "decimal": "integer nonPositiveInteger negativeInteger long int short byte nonNegativeInteger unsignedLong unsignedInt unsignedShort"
    " unsignedByte positiveInteger",
    "duration": "yearMonthDuration dayTimeDuration",
    "dateTime": "dateTimeStamp",
}
PRIMITIVE = {name: base for base, names in DERIVED.items() for name in names.split()}
WITH_LENGTH = ("string", "anyURI", "QName", "NOTATION", "hexBinary", "base64Binary", "NMTOKENS", "IDREFS", "ENTITIES")
WITHOUT_BOUNDS = ("boolean", *WITH_LENGTH)
RELATIONS = ["equal", "unequal", "identical", "distinct", "less", "greater", "incomparable"]


class Unreadable(Exception):
    """A row that cannot become a vector. The message says why."""


def normalized(datatype, text):
    """The text after the whitespace processing of the datatype, which turns the content of a document into a literal."""
    if datatype in ("string", "anySimpleType", "anyAtomicType"):
        return text
    replaced = text.translate({9: " ", 10: " ", 13: " "})
    return replaced if datatype == "normalizedString" else " ".join(part for part in replaced.split(" ") if part)


def check_applicable(datatype, facets):
    """Refuses facets that no restriction of a datatype can have.

    Other languages measure the text of any literal. In XSD the length belongs to the value, the numbers and the dates have
    none, and only the decimals have digits.
    """
    primitive = PRIMITIVE.get(datatype, datatype)
    for name, value in facets:
        if name in ("length", "minLength", "maxLength") and primitive not in WITH_LENGTH:
            raise Unreadable(f"{name} does not apply to {datatype}, so there is no such datatype")
        if name in ("length", "minLength", "maxLength") and primitive in ("hexBinary", "base64Binary"):
            raise Unreadable(f"the length of {datatype} is counted in octets and not in characters")
        if name in ("minInclusive", "minExclusive", "maxInclusive", "maxExclusive") and primitive in WITHOUT_BOUNDS:
            raise Unreadable(f"{name} does not apply to {datatype}, so there is no such datatype")
        if name in ("totalDigits", "fractionDigits") and primitive != "decimal":
            raise Unreadable(f"{name} does not apply to {datatype}, so there is no such datatype")
        if name == "fractionDigits" and datatype != "decimal" and value != "0":
            raise Unreadable(f"fractionDigits is fixed to 0 for {datatype}, so there is no such datatype")


class Reading:
    """What one source says.

    `normalizes` is set for a source that hands over the content of an element or an attribute, or that normalizes a text
    before it looks at it. Its texts are normalized here, because a literal is what is left after that. `standards` is the
    directory with the texts of the standards, whose examples are withheld from the expressions.
    """

    def __init__(self, source, normalizes=False, standards=None):
        self.source = source
        self.normalizes = normalizes
        self.standards = standards
        self.vectors = {}
        self.expressions = {}
        self.withheld = {}
        self.copied = set()
        self.unread = []

    def literal(self, test, datatype, literal, valid=True, canonical=None, context=None, definition=None, edition=None):
        """Notes that a literal is or is not valid. A relation or a canonical representation holds for valid ones only.

        A source that answers for both editions of XSD says which one it means, and its two answers stand side by side.
        """
        if datatype not in DATATYPES:
            raise Unreadable(f"{datatype} is no built-in datatype")
        subject = {"definition": definition} if definition else {"datatype": datatype}
        if context:
            subject["context"] = context
        vector = self._vector(test, subject, self._text(datatype, literal), valid, edition)
        if canonical is not None:
            if vector.setdefault("canonical", canonical) != canonical:
                raise Unreadable(f"the source also gives the canonical form {vector['canonical']!r}")
        return vector

    def definition(self, test, definition, valid, edition=None, context=None):
        """Notes that a user-defined datatype may or may not be defined. The edition is that of `literal`."""
        subject = {"definition": definition, "context": context} if context else {"definition": definition}
        self._vector(test, subject, None, valid, edition)

    def relation(self, test, kind, left, right, context=None, edition=None):
        """Notes a relation between two values, each given as the name of a datatype and a literal of it."""
        if kind not in RELATIONS:
            raise ValueError(kind)
        if kind not in ("unequal", "distinct") and PRIMITIVE.get(left[0], left[0]) != PRIMITIVE.get(right[0], right[0]):
            raise Unreadable(f"{left[0]} and {right[0]} share no value, so the source converts one of them first")
        self.literal(test, *right, context=context, edition=edition)
        vector = self.literal(test, *left, context=context, edition=edition)
        others = vector.setdefault(kind, {}).setdefault(right[0], [])
        text = self._text(*right)
        if text not in others:
            others.append(text)

    def expression(self, test, expression, result=None, error=None, is_copied=False, **environment):
        """Notes the value of an expression, as datatypes with literals, or the codes of the error that it ends with.

        `environment` holds the other keys of the vector. Of two tests that name errors, both have to be right. `is_copied` is
        set for an expression from a test suite of W3C. It is withheld wherever else the source has it.
        """
        if MAIL_ADDRESS.search(expression):
            raise Unreadable("a mail address, which can be the one of a person")
        subject = {"expression": expression, **{name: value for name, value in environment.items() if value}}
        outcome = {"result": result} if error is None else {"error": list(error)}
        text = squeezed(expression)
        if is_copied and text not in self.copied:
            self._withhold(text)
        is_from_standard = is_example(expression, self.standards)
        vectors = self.withheld if is_from_standard or text in self.copied else self.expressions
        vector = vectors.setdefault(json.dumps(subject, sort_keys=True), {**subject, **outcome, "tests": []})
        if error and vector.get("error"):
            outcome["error"] = [code for code in vector["error"] if code in error]
        elif "error" in vector and error is not None:
            outcome["error"] += vector["error"]
        if vector.keys() & {"result", "error"} != outcome.keys() or vector.get("result") != result or error and not outcome["error"]:
            raise Unreadable(f"the source gives another result too, see {vector['tests'][0]}")
        vector.update(outcome)
        if test not in vector["tests"]:
            vector["tests"].append(test)
        if is_from_standard:
            raise Unreadable("an example of the standard, whose licence allows no copy")
        if text in self.copied:
            raise Unreadable(COPIED)

    def _withhold(self, text):
        """Takes an expression out of the vectors that the repository holds, in every context."""
        self.copied.add(text)
        for key in [key for key, vector in self.expressions.items() if squeezed(vector["expression"]) == text]:
            self.withheld[key] = self.expressions.pop(key)
            for test in self.withheld[key]["tests"]:
                self.skip(test, COPIED)

    def skip(self, test, reason):
        """Lists a row that does not become a vector."""
        self.unread.append((test, " ".join(str(reason).split())))

    def tests(self):
        """The names of all rows, those that became a vector and those that did not."""
        return self.read() | {test for test, _ in self.unread}

    def read(self):
        """The names of the rows that became a vector."""
        return {test for vector in (*self.vectors.values(), *self.expressions.values()) for test in vector["tests"]}

    def rest(self, file, text, marker, reasons, start=1):
        """Lists the rows of a file that left no trace so far, as one row with their number for each reason.

        `marker` finds the lines where a row begins. The lines that stand further to the right below it belong to it. Each of
        `reasons` is an expression and the reason for the rows that it is found in, and the first one counts.
        """
        lines = text.split("\n")
        seen = {int(match.group(1)) for test in self.tests() if (match := re.match(rf"{re.escape(file)}:(\d+)", test))}
        found = collections.Counter()
        for at, line in enumerate(lines[start - 1 :], start):
            if re.match(r"\s*(//|/?\*|import\b)", line) or not re.search(marker, line):
                continue
            depth, end = len(line) - len(line.lstrip()), at
            while end < len(lines) and (not lines[end].strip() or len(lines[end]) - len(lines[end].lstrip()) > depth):
                end += 1
            if seen.isdisjoint(range(at, end + 1)):
                row = "\n".join(lines[at - 1 : end])
                reason = next((reason for expression, reason in reasons if re.search(expression, row)), None)
                if reason is None:
                    raise ValueError(f"nothing says why {file}:{at} is not read: {row}")
                found[reason] += 1
        for reason, count in found.items():
            self.skip(f"{file} ({count} {'row' if count == 1 else 'rows'})", reason)

    def _text(self, datatype, text):
        if text is None:
            raise Unreadable("there is no literal")
        if any(0xD800 <= ord(character) < 0xE000 for character in text):
            raise Unreadable("a lone surrogate is in no Unicode text")
        if MAIL_ADDRESS.search(text):
            raise Unreadable("a mail address, which can be the one of a person")
        return normalized(datatype, text) if self.normalizes else text

    def _vector(self, test, subject, literal, valid, edition=None):
        key = json.dumps([subject, literal, edition], sort_keys=True)
        vector = self.vectors.setdefault(key, {**subject, "literal": literal, "valid": valid, "tests": []})
        if vector["valid"] != valid:
            raise Unreadable(f"the source contradicts itself, see {vector['tests'][0]}")
        if test not in vector["tests"]:
            vector["tests"].append(test)
        return vector

    def lines(self):
        """The vectors as lines of JSON, in an order that depends on nothing but what they say."""
        def order(vector):
            datatype = vector.get("datatype")
            place = DATATYPES.index(datatype) if datatype else len(DATATYPES)
            about = json.dumps([vector.get("definition"), vector.get("context")], sort_keys=True)
            return (place, about, vector["literal"] is not None, vector["literal"] or "", vector["valid"])

        for vector in sorted(self.vectors.values(), key=order):
            line = {name: vector[name] for name in ("datatype", "definition", "context", "literal", "valid", "canonical")
                    if vector.get(name) is not None}
            for kind in RELATIONS:
                if kind in vector:
                    line[kind] = {datatype: sorted(others) for datatype, others in sorted(vector[kind].items())}
            line["tests"] = {self.source: vector["tests"]}
            yield json.dumps(line, separators=(",", ":"))

    def expression_lines(self, vectors):
        """Vectors about expressions as lines of JSON, in the order of their expressions."""
        for _, vector in sorted(vectors.items()):
            line = {name: value for name, value in vector.items() if name != "tests"}
            yield json.dumps(line | {"tests": {self.source: vector["tests"]}}, separators=(",", ":"))
