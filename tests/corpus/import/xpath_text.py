"""What an expression of XPath needs from its context, and how a value is written as one."""

import re

COMMENT = re.compile(r"\(:(?:(?!\(:|:\)).)*:\)", re.DOTALL)
STRING = re.compile(r'"(?:[^"]|"")*"|\'(?:[^\']|\'\')*\'')
NAME = r"[^\W\d][\w.-]*"
PIECES = re.compile(
    rf"(?P<string>\"\")|(?P<number>(?:\.\d+|\d+(?:\.\d*)?)(?:[eE][+-]?\d+)?)|(?P<variable>\$\s*{NAME}(?::{NAME})?)"
    rf"|(?P<name>{NAME}(?::{NAME})?)|(?P<mark>::|//|\.\.|<<|>>|[^\s\w])"
)
WORDS = ("and", "or", "eq", "ne", "lt", "le", "gt", "ge", "is", "div", "idiv", "mod", "to", "union", "intersect", "except")
CLAUSES = ("then", "else", "return", "in", "satisfies")
TYPES = ("instance", "of", "as", "treat", "cast", "castable")
# The functions that look at the context when they are called without an argument, and those that always need a node.
WITHOUT_ARGUMENT = ("string", "number", "string-length", "normalize-space", "name", "local-name", "namespace-uri", "root", "base-uri", "position", "last")
OF_NODES = ("id", "idref", "lang", "element-with-id", "doc", "doc-available", "collection", "node", "text", "comment", "element", "attribute",
            "document-node", "processing-instruction", "schema-element", "schema-attribute")  # fmt: skip


def pieces(expression):
    """The kinds and the texts of the tokens, with every string as an empty one and without the comments."""
    text = STRING.sub('""', expression)
    while text != (text := COMMENT.sub(" ", text)):
        pass
    return [(match.lastgroup, match.group().removeprefix("fn:")) for match in PIECES.finditer(text)]


def needs_context(expression):
    """Whether the value depends on a node, a document or the context item, as far as the tokens tell.

    A predicate has its own context item. It is a node only if the sequence before the predicate has one.
    """
    items = [("mark", ""), *pieces(expression), *[("mark", "")] * 3]
    is_type, depth = False, 0
    for at, (kind, text) in enumerate(items[1:-3], 1):
        before, given = items[at - 1], [text for _, text in items[at + 1 : at + 4]]
        depth += (text == "[") - (text == "]")
        ends_operand = before[0] in ("string", "number", "variable") or before[1] in (")", "]") or before[0] == "name" and not is_keyword(before[1])
        was_type, is_type = is_type, text in ("of", "as") and before[1] in TYPES
        if was_type or is_type or depth:
            continue
        if text in ("/", "//", "@", "::", "..", ".") or text == "*" and not ends_operand:
            return True
        if kind == "name" and given[0] == "(":
            if text in OF_NODES and given[1:] != ["(", ")"] or text in WITHOUT_ARGUMENT and given[1] == ")":
                return True
        elif kind == "name" and not (is_keyword(text) and (ends_operand or text in ("some", "every", "for", "if"))):
            return True
    return False


def is_keyword(text):
    return text in WORDS + CLAUSES + TYPES or text in ("some", "every", "for", "if")


def variables(expression):
    """The names of the variables in an expression."""
    return {text.lstrip("$ \t\n") for kind, text in pieces(expression) if kind == "variable"}


def numeral(number):
    """A number of Python as a literal of XSD."""
    text = {"nan": "NaN", "inf": "INF", "-inf": "-INF"}.get(str(number), str(number))
    return text.removesuffix(".0") if isinstance(number, float) and "e" not in text else text.replace("e+", "E").replace("e", "E")


def string(text):
    """A string literal."""
    return '"' + text.replace('"', '""') + '"'


def call(datatype, literal):
    """The constructor function of a datatype with a literal."""
    return f"xs:{datatype}({string(literal)})"
