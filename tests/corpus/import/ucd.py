"""The Unicode Character Database: which characters `\\p{...}` matches, at the edges of each block and category."""

import re

ROW = re.compile(r"^([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s*;\s*([^#\n]+?)\s*(?:#.*)?$", re.MULTILINE)


def rows(path):
    for match in ROW.finditer(path.read_text("utf-8")):
        first, last, name = match.groups()
        yield int(first, 16), int(last or first, 16), name


def is_char(code):
    """Whether the `Char` production of XML has the code point. No other one can be in a literal."""
    return code in (0x9, 0xA, 0xD) or 0x20 <= code <= 0xD7FF or 0xE000 <= code <= 0xFFFD or 0x10000 <= code <= 0x10FFFF


def read(directory, reading):
    for first, last, name in rows(directory / "Blocks.txt"):
        # Section G.4.2.3 of XSD 1.1 Part 2 removes the spaces of a block name.
        edges(reading, f"Blocks.txt {name}", f"\\p{{Is{name.replace(' ', '')}}}", first, last, lambda code: not first <= code <= last)
    categories = list(rows(directory / "DerivedGeneralCategory.txt"))
    of = {code: name for first, last, name in categories for code in (first, last)}
    for first, last, name in categories:
        edges(reading, f"DerivedGeneralCategory.txt {first:04X}", f"\\p{{{name}}}", first, last, lambda code: of[code] != name)


def edges(reading, test, pattern, first, last, is_outside):
    """The first and the last character match, and their neighbours do not when they belong elsewhere."""
    if not is_char(first) and not is_char(last):
        reading.skip(test, "surrogates, controls and noncharacters that no literal can hold")
        return
    definition = {"base": "string", "facets": [["pattern", pattern]]}
    for code, inside in ((first, True), (last, True), (first - 1, False), (last + 1, False)):
        if 0 <= code <= 0x10FFFF and is_char(code) and (inside or is_outside(code)):
            reading.literal(test, "string", chr(code), inside, definition=definition)
