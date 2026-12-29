"""Patterns of XPath, SHACL and ShEx, as far as they are regular expressions of XSD with the same meaning.

Those languages take a pattern that matches a part of a text, and anchors tie it to the ends. In XSD a pattern has to match
the whole literal, and `^` and `$` are ordinary characters.
"""

import re

from vectors import Unreadable

# The escapes of section G.4.2 of XSD 1.1 Part 2.
ESCAPE = re.compile(r"\\(?:[nrt\\|.?*+(){}\[\]^-]|[sSiIcCdDwW]|[pP]\{[^{}]*\})")
CLASS = re.compile(r"\[[^\[\]]*\]")
GROUP = re.compile(r"\([^()]*\)")
OF_XPATH = re.compile(r"\(\?|[*+?}]\?")
OTHER_CHARACTER = re.compile("[^\t\n\r\x20-\ud7ff\ue000-\ufffd\U00010000-\U0010ffff]")


def check(pattern):
    """Refuses a pattern that another language allows and XSD does not. It does not look for every fault."""
    if OTHER_CHARACTER.search(pattern):
        raise Unreadable("a pattern with a character that no XML document can hold")
    if "\\" in ESCAPE.sub("", pattern):
        raise Unreadable("a pattern with a backslash that starts no escape of XSD")
    if OF_XPATH.search(outside_classes(pattern)):
        raise Unreadable("a pattern with a group or a quantifier that XSD does not have")


def outside_classes(pattern):
    """The pattern with `a` in place of each escape and each character class."""
    rest, shorter = None, ESCAPE.sub("a", pattern)
    while rest != shorter:
        rest, shorter = shorter, CLASS.sub("a", shorter)
    return rest


def is_plain(pattern):
    """Whether the pattern has no anchor, so that it is the same expression in both languages."""
    return not set("^$") & set(outside_classes(pattern))


def whole(pattern):
    """The regular expression of XSD for a pattern that is tied to both ends of the text."""
    check(pattern)
    inner = pattern[1:-1]
    if not outside_classes(pattern).startswith("^") or not outside_classes(pattern).endswith("$"):
        raise Unreadable("a pattern that matches a part of the text")
    rest, shorter = None, outside_classes(inner)
    while rest != shorter:
        rest, shorter = shorter, GROUP.sub("a", shorter)
    if not is_plain(inner) or "|" in rest:
        raise Unreadable("a pattern with an anchor that ties one of its parts alone")
    return inner
