"""Finds the literals in a piece of Turtle. The files that are read write every literal in one of these forms."""

import re

LITERAL = re.compile(r'(?:"""((?:[^"\\]|\\.|"(?!""))*)"""|"((?:[^"\\]|\\.)*)"|\'((?:[^\'\\]|\\.)*)\')(?:\^\^(?:xsd:(\w+)|<http://www\.w3\.org/2001/XMLSchema#(\w+)>))?(?!\w|@)|(?<![\w:#"\'./<-])([+-]?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?|true|false)(?![\w">])', re.DOTALL)


def literals(text):
    """The datatype and the literal of each one, a plain one as a `string`."""
    for match in LITERAL.finditer(text):
        long, double, single, prefixed, full, bare = match.groups()
        if bare is None:
            quoted = next(text for text in (long, double, single) if text is not None)
            yield prefixed or full or "string", quoted.encode("latin-1", "backslashreplace").decode("unicode_escape")
        elif bare in ("true", "false"):
            yield "boolean", bare
        else:
            yield "double" if "e" in bare.lower() else "decimal" if "." in bare else "integer", bare


def without_comments(text):
    return re.sub(r"^\s*#.*$", "", text, flags=re.MULTILINE)
