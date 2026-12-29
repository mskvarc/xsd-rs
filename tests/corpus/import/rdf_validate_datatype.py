"""rdf-validate-datatype: a table of literals with their datatype and whether they are valid."""

import c_like
from vectors import Unreadable


def read(directory, reading):
    items = c_like.tokens((directory / "test/test-validate-term.ts").read_text("utf-8"))
    start = next(at for at, item in enumerate(items) if item.text == "testCases")
    start = next(at for at in range(start, len(items)) if items[at].text == "=") + 1
    for row in c_like.split(c_like.group(items, start)[0]):
        literal, datatype, valid = c_like.split(row[1:-1])[:3]
        test = f"test-validate-term.ts:{row[0].line}"
        try:
            reading.literal(test, datatype[-1].text, c_like.string(literal), valid[0].text == "true")
        except Unreadable as reason:
            reading.skip(test, reason)
