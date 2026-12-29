"""parse-number-fxx-test-data: numerals with the bits of the `f32` and the `f64` that they stand for.

The two short files become vectors. A numeral equals the one before it when both have the same bits. The two long files,
667,537 rows, are for the reader that compares the bits themselves.
"""

import re

from vectors import Unreadable

NUMERAL = re.compile(r"[+-]?(\d+(\.\d*)?|\.\d+)([eE][+-]?\d+)?")
INFINITY = {"7F800000": "INF", "FF800000": "-INF", "7FF0000000000000": "INF", "FFF0000000000000": "-INF"}


def read(directory, reading):
    for name in ("freetype-2-7.txt", "tencent-rapidjson.txt"):
        last = {}
        for line, row in enumerate((directory / name).read_text("ascii").splitlines(), 1):
            _, single, double, literal = row.split(" ")
            for datatype, bits in (("float", single), ("double", double)):
                test = f"{name}:{line}"
                try:
                    if not NUMERAL.fullmatch(literal):
                        raise Unreadable("no numeral of XSD")
                    if bits in INFINITY:
                        reading.relation(test, "equal", (datatype, literal), (datatype, INFINITY[bits]))
                    elif last.get(datatype, (None,))[0] == bits:
                        reading.relation(test, "equal", (datatype, literal), (datatype, last[datatype][1]))
                    else:
                        reading.literal(test, datatype, literal)
                    last[datatype] = bits, literal
                except Unreadable as reason:
                    reading.skip(test, reason)
