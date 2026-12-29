"""double-conversion: random doubles and floats with the shortest digits that read back as the same number.

Section E.1 of XSD 1.1 Part 2 has other digits for two groups of numbers. For 48 powers of two it needs one digit more than the
shortest text, so no power of two is read, and the source has none. A number in the middle between two texts of the shortest
length gets the larger one from the section, and here the one with the even digit. The rows where these differ are left out.
"""

import decimal
import re
import struct

from vectors import Unreadable

ROW = re.compile(r'^  \{(\S+?)f?, "(\d+)", (-?\d+)\},?$', re.MULTILINE)
FILES = {"gay-shortest.cc": ("double", ">d", 0xFFFFFFFFFFFFF), "gay-shortest-single.cc": ("float", ">f", 0x7FFFFF)}


def read(directory, reading):
    for name, (datatype, layout, mantissa) in FILES.items():
        text = (directory / name).read_text("latin-1")
        for at, (literal, digits, point) in enumerate(ROW.findall(text)):
            test = f"{name}[{at}]"
            packed = struct.pack(layout, float(literal))
            exact = "".join(map(str, decimal.Decimal(*struct.unpack(layout, packed)).as_tuple().digits)).rstrip("0")
            try:
                if not int.from_bytes(packed, "big") & mantissa:
                    raise Unreadable("a power of two, whose canonical form can have one digit more")
                if exact == f"{digits}5":
                    raise Unreadable("a number in the middle between two texts, which the source rounds down and section E.1 rounds up")
                reading.literal(test, datatype, literal, canonical=f"{digits[0]}.{digits[1:] or '0'}E{int(point) - 1}")
            except Unreadable as reason:
                reading.skip(test, reason)
