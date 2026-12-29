"""Vectors written for this crate. Each one is named after the rule of `tests/rules/identifiers.txt` that decides it.

They are put together from parts that a rule allows, or from such parts with one fault, and never from the answer of a
program that validates literals. A canonical form is put together from the same parts.
"""

import base64
import itertools

import xsd_rs_temporal
from xsd_rs_temporal import OTHER_DIGITS

SIGNS = ("", "+", "-")
SPACES = ("\t", "\n", "\r", " ")
CONTROLS = [chr(code) for code in (*range(0x00, 0x09), 0x0B, 0x0C, *range(0x0E, 0x20), 0xFFFE, 0xFFFF)]
WORDS = ("a", "token", "Zebra", "x1", "_id", "été", "жоо", "日本", "ß", "A-B", "a.b", "Ωmega", "i", "wort", "name", "q_r", "Ab", "zz9", "ñu", "k-")
BOUNDS = {
    "integer": (None, None), "nonPositiveInteger": (None, 0), "negativeInteger": (None, -1), "nonNegativeInteger": (0, None), "positiveInteger": (1, None),
    "long": (-(2**63), 2**63 - 1), "int": (-(2**31), 2**31 - 1), "short": (-(2**15), 2**15 - 1), "byte": (-(2**7), 2**7 - 1),
    "unsignedLong": (0, 2**64 - 1), "unsignedInt": (0, 2**32 - 1), "unsignedShort": (0, 2**16 - 1), "unsignedByte": (0, 2**8 - 1),
}  # fmt: skip


def read(directory, reading):
    def note(datatype, rule, literals, valid=True):
        for literal in literals:
            literal, canonical = literal if isinstance(literal, tuple) else (literal, None)
            reading.literal(rule, datatype, literal, valid, canonical)

    booleans(note)
    numbers(note)
    integers(note)
    floats(note)
    binaries(note)
    texts(note)
    names(note)
    xsd_rs_temporal.write(note, reading.relation)


def booleans(note):
    note("boolean", "BOOL-4", [("true", "true"), ("1", "true"), ("false", "false"), ("0", "false")])
    for word in ("true", "false"):
        cases = ("".join(letters) for letters in itertools.product(*((letter, letter.upper()) for letter in word)))
        note("boolean", "BOOL-2", (text for text in cases if text != word), False)
    note("boolean", "BOOL-2", ["", "yes", "no", "on", "off", "t", "f", "00", "01", "+1", "-0", "1.0", "true false", "0 1", *map(str, range(2, 102))], False)
    for text, space in itertools.product(("true", "false", "1", "0"), SPACES):
        note("boolean", "BOOL-2", [space + text, text + space, space + text + space], False)


def numeral_faults():
    """Texts that no numeric datatype has, each with the rule of `decimal` that refuses it."""
    for one in OTHER_DIGITS:
        for text in (one, f"1{one}", f"-{one}{chr(ord(one) + 1)}", f"+{one}0"):
            yield "DEC-4", text
    yield from (("DEC-5", text) for text in ("", ".", "+", "-", "+.", "-.", "1.2.3", "1..2", "..", "INF1", "0x10", "1,5", "1 000", "1'000", "½", "Ⅳ", "²"))
    for number in ("1", "-25", "+30", "007"):
        yield from (("DEC-5", number + after) for after in ("e", "E+", "%", "f", "_1", ",0", "+", "-", "x", " ", "\t", "\n", "\r", "\u00a0", "\u3000", "\ufeff", "\0"))
        yield from (("DEC-5", before + number) for before in ("$", "#", "e", "+-", "-+", "--", "++", " ", "\t", "\n", "\r", "\u00a0", "\u2212"))


def numbers(note):
    for sign, zeros, whole, fraction in itertools.product(SIGNS, ("", "00"), ("0", "1", "42", "100", "7000", "98765432109876543210"), ("", ".", ".0", ".5", ".250", ".0010")):
        digits = fraction.strip(".").rstrip("0")
        minus = "-" if sign == "-" and (whole != "0" or digits) else ""
        note("decimal", "DEC-8" if digits else "DEC-7", [(sign + zeros + whole + fraction, f"{minus}{whole}.{digits}" if digits else minus + whole)])
    note("decimal", "DEC-3", [(".5", "0.5"), ("+.50", "0.5"), ("-.05", "-0.05"), (".0", "0"), ("-.0", "0"), ("1.", "1")])
    note("decimal", "DEC-13", [("1234567890123456", "1234567890123456"), ("0.1234567890123456", "0.1234567890123456"), ("9" * 400, "9" * 400)])
    for rule, text in numeral_faults():
        note("decimal", rule, [text], False)
    note("decimal", "DEC-5", ["INF", "+INF", "-INF", "NaN", "1e0", "1E5", "-1.5e-3", "+.5E+1"], False)


def integers(note):
    for datatype, (low, high) in BOUNDS.items():
        if low is None or high is None:
            inside = range(low, low + 150) if low is not None else range(high, high - 150, -1) if high is not None else range(-60, 60)
        else:
            inside = [*range(low, low + 60), *range(high - 60, high + 1)]
        note(datatype, "INT-5", ((str(value), str(value)) for value in inside))
        for value in inside[::2]:
            sign, digits = "-" if value < 0 else "+", str(abs(value))
            note(datatype, "INT-3", [(f"{sign}{digits}", str(value)), (f"{sign.strip('+')}000{digits}", str(value))])
        if low is not None:
            note(datatype, "INT-5", (str(low - step) for step in range(1, 101)), False)
        if high is not None:
            note(datatype, "INT-5", (str(high + step) for step in range(1, 101)), False)
        for rule, text in numeral_faults():
            note(datatype, "INT-2" if rule == "DEC-5" else rule, [text], False)
        note(datatype, "INT-2", ["1.", "1.0", ".0", "0.", "-1.0", "+0.0", "1e0", "1E2", "INF", "-INF", "NaN"], False)
    for datatype in ("nonPositiveInteger", "nonNegativeInteger", "unsignedLong", "unsignedInt", "unsignedShort", "unsignedByte"):
        note(datatype, "INT-12", [("0", "0"), ("+0", "0"), ("-0", "0"), ("-000", "0")])
    for datatype in ("negativeInteger", "positiveInteger"):
        note(datatype, "INT-7" if datatype == "negativeInteger" else "INT-9", ["0", "+0", "-0", "-000"], False)
    for datatype, limit in (("byte", 127), ("unsignedByte", 255), ("long", 2**63 - 1)):
        note(datatype, "INT-17", [(f"{'0' * 300}{limit}", str(limit))])
        note(datatype, "INT-17", [f"{'0' * 300}{limit + 1}", "9" * 300], False)


def floats(note):
    for datatype in ("float", "double"):
        for digits, power in itertools.product(("1", "15", "125", "99", "7"), range(-20, 21)):
            canonical = f"{digits[0]}.{digits[1:] or '0'}E{power + len(digits) - 1}"
            note(datatype, "FLT-13", [(f"{digits}E{power}", canonical), (f"-00{digits}.00e{power:+}", f"-{canonical}")])
        note(datatype, "FLT-12", [("INF", "INF"), ("+INF", "INF"), ("-INF", "-INF"), ("NaN", "NaN"), ("0", "0.0E0"), ("+0.0", "0.0E0"), (".0e9", "0.0E0")])
        note(datatype, "FLT-10", [("-0", "-0.0E0"), ("-0.0", "-0.0E0"), ("-0E5", "-0.0E0"), ("-1E-400", "-0.0E0"), ("1E-400", "0.0E0")])
        note(datatype, "FLT-9", [("1E400", "INF"), ("-1E400", "-INF"), (f"1{'0' * 400}", "INF"), ("1E99999999999999999999", "INF"), ("1E-99999999999999999999", "0.0E0")])
        note(datatype, "FLT-4", [("1.E1", "1.0E1"), (".5E1", "5.0E0"), ("5e+1", "5.0E1"), ("5e001", "5.0E1"), ("123.456", "1.23456E2")])
        note(datatype, "FLT-5", ["inf", "Inf", "+inf", "-inf", "infinity", "Infinity", "-Infinity", "nan", "NAN", "Nan", "+NaN", "-NaN", "++INF", "INF ", " INF", "I NF", "1INF", "INFE1"], False)
        note(datatype, "FLT-4", ["e1", "E", ".e1", "1e", "1E+", "1E-", "1e1.5", "1e.5", "1e1e1", "1 e1", "1e 1", "1e+-1", "0x1p3", "1p3", "1.5f", "1d", "1e1_0", "1e\u0661"], False)
        for rule, text in numeral_faults():
            note(datatype, "FLT-3" if rule == "DEC-5" else rule, [text], False)
    note("float", "FLT-8", [("16777217", "1.6777216E7"), ("16777219", "1.677722E7"), ("3.4028234664E38", "3.4028235E38")])
    # The exact values lie in the middle between two texts of the shortest length, or are powers of two that need one digit more.
    note("float", "FLT-14", [("2097152.25", "2.0971523E6"), ("-2097152.25", "-2.0971523E6"), ("1155804.25", "1.1558043E6"), ("3000000.25", "3.0000003E6")])
    note("float", "FLT-14", [(str(2**87), "1.54742505E26")])
    note("double", "FLT-14", [("100854678508111.125", "1.0085467850811113E14"), ("100000000000000.125", "1.0000000000000013E14"), ("100000000000000.625", "1.0000000000000063E14")])
    note("double", "FLT-14", [("5.684341886080801486968994140625E-14", "5.6843418860808015E-14")])
    note("float", "FLT-9", [("3.4028236E38", "INF"), ("7E-46", "0.0E0")])
    note("double", "FLT-8", [("9007199254740993", "9.007199254740992E15"), ("1.7976931348623157E308", "1.7976931348623157E308")])


def binaries(note):
    note("hexBinary", "HEX-4", ((f"{octet:02x}", f"{octet:02X}") for octet in range(256)))
    note("hexBinary", "HEX-2", [("", ""), ("00", "00"), ("0FB7", "0FB7"), ("0fB70Fb7", "0FB70FB7")])
    note("hexBinary", "HEX-2", (f"{octet:X}" * 3 for octet in range(16)), False)
    note("hexBinary", "HEX-2", (f"{octet:x}" for octet in range(16)), False)
    for text in ("00", "0F", "ab12", "FFFFFF"):
        faults = ("0x", "#", "\\x", "G", "g0", "zz", " ", "\t", "\n", "\r", "-", "+", ":", "=", ".0", "O0", "\u0661\u0661", "\uff10\uff10")
        note("hexBinary", "HEX-2", (literal for fault in faults for literal in (text + fault, fault + text, text + fault + text)), False)
    coded = [base64.b64encode(bytes([octet])).decode() for octet in range(256)]
    note("base64Binary", "B64-8", ((text, text) for text in coded))
    # Section 10 of RFC 4648.
    note("base64Binary", "B64-7", ((text, text) for text in ("", "Zg==", "Zm8=", "Zm9v", "Zm9vYg==", "Zm9vYmE=", "Zm9vYmFy")))
    note("base64Binary", "B64-4", [("Z m 9 v", "Zm9v"), ("Zm9v YmFy", "Zm9vYmFy"), ("Z g = =", "Zg=="), ("Zg ==", "Zg=="), ("Z m 8 =", "Zm8="), ("Zm9 vYg==", "Zm9vYg==")])
    alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
    note("base64Binary", "B64-5", (f"A{letter}==" for letter in alphabet if letter not in "AQgw"), False)
    note("base64Binary", "B64-5", (f"AA{letter}=" for letter in alphabet if letter not in "AEIMQUYcgkosw048"), False)
    note("base64Binary", "B64-4", (text for full in ("Zm9v", "Zg==", "Zm8=", "Zm9vYg==") for text in (f" {full}", f"{full} ", f"{full[:2]}  {full[2:]}", f" {full} ", full[:3], full[:1], f"{full}Z")), False)
    note("base64Binary", "B64-2", (f"{full}{fault}" for full in ("Zm9v", "Zg==", "Zm8=", "Zm9vYmFy", "") for fault in ("\n", "\t", "\r\n", "Zm-_", "Zm9.", "Zm9*", "Zm,v", "Z\nm9v", "Z\tm9v", "Zm9\u00e9")), False)
    note("base64Binary", "B64-4", ("=", "==", "====", "Z===", "=Zm9", "Z=m9", "Zg==Zg==", "Zg=v", "Zm8=Zm9v", "Zm9v=", "Zm9v=="), False)


def texts(note):
    plain = [*map(chr, range(0x21, 0x7F)), "", "\u0085", "\u00a0", "\u2028", "\u200b", "\ufeff", "\ue000", "\ufffd", "\U00010000", "\U0010ffff", "e\u0301", "\u00e9", *WORDS]
    phrases = [f"{first} {second}" for first, second in itertools.product(WORDS[:10], WORDS[10:])]
    for datatype, rule in (("string", "STR-1"), ("normalizedString", "NSTR-1"), ("token", "TOK-1"), ("anyURI", "URI-1")):
        note(datatype, rule, ((text, text) for text in (*plain, *phrases)))
        faults = [text for control in CONTROLS for text in (control, f"a{control}", f"{control}a", f"a{control}b", f"a {control}", f"{control}{control}", f"été{control}")]
        note(datatype, "STR-1" if datatype != "anyURI" else "URI-1", faults, False)
    spaced = [(" a", "leading"), ("a ", "trailing"), ("a  b", "double"), (" ", "single")]
    note("string", "STR-3", ((text, text) for text in (*(text for text, _ in spaced), "\t", "\n", "a\r\nb", "a\tb")))
    note("normalizedString", "NSTR-1", ((text, text) for text, _ in spaced))
    note("anyURI", "URI-3", ((text, text) for text in (*(text for text, _ in spaced), "%", "%zz", "http://[", "a\nb", "::", "#a#b", "http://example.org:99999", "\\")))
    for word in WORDS:
        broken = [text for space in "\t\n\r" for text in (space + word, word + space, f"{word}{space}{word}", f"{word} {space}{word}")]
        note("normalizedString", "NSTR-1", broken, False)
        note("token", "TOK-1", [*broken, f" {word}", f"{word} ", f"{word}  {word}", f" {word} "], False)
    primary = ("en", "fr", "de", "i", "x", "zh", "sgn", "abcdefgh", "EN", "qaa", "sr", "az")
    note("language", "LANG-1", ((tag + rest, tag + rest) for tag in primary for rest in ("", "-US", "-us", "-Latn", "-419", "-1996", "-a-bb-ccc", "-12345678", "-x-1", "-0", "-Latn-RS", "-Hans-CN", "-1-2-3-4-5-6-7", "-abcdefgh-ijklmnop", "-u-co-phonebk", "-9a", "-Z")))
    note("language", "LANG-1", (text for tag in primary for text in (f"{tag}-", f"-{tag}", f"{tag}--US", f"{tag}_US", f"{tag}-123456789", f"{tag} ", f" {tag}", f"{tag} US", f"{tag}1", f"1{tag}", f"{tag}-\u00e9t\u00e9", f"{tag}*", f"{tag}-*", f"{tag}-U.S", f"{tag}\n", f"{tag}-US-", f"{tag}-\u0661", f"{tag}:US")), False)
    note("language", "LANG-1", ("abcdefghi", "42", "-", "\u00e9n"), False)
    note("language", "LANG-4", ("",), False)


# Both ends of each range of `NameStartChar` and of `NameChar` in XML 1.0 (Fifth Edition), and characters beside them.
STARTS = [
    chr(code) for code in (0x41, 0x5A, 0x5F, 0x61, 0x7A, 0xC0, 0xD6, 0xD8, 0xF6, 0xF8, 0x2FF, 0x370, 0x37D, 0x37F, 0x1FFF, 0x200C, 0x200D, 0x2070, 0x218F,
    0x2C00, 0x2FEF, 0x3001, 0xD7FF, 0xF900, 0xFDCF, 0xFDF0, 0xFFFD, 0x10000, 0xEFFFF)
]  # fmt: skip
CONTINUES = ["-", ".", "0", "9", *map(chr, (0xB7, 0x300, 0x36F, 0x203F, 0x2040))]
OUTSIDE = [
    *"!\"#$%&'()*+,/;<=>?@[\\]^`{|}~",
    *map(chr, (0x7F, 0xB6, 0xB8, 0xBF, 0xD7, 0xF7, 0x37E, 0x2000, 0x200B, 0x200E, 0x2041, 0x206F, 0x2190, 0x2BFF, 0x2FF0, 0x3000, 0xE000, 0xF8FF, 0xFDD0, 0xFDEF, 0xF0000, 0x10FFFF)),
]


def names(note):
    names = [name for start in STARTS for name in (start, f"{start}a", f"a{start}", f"_{start}", f"{start}-1", f"x.{start}")]
    names += [name for inner in CONTINUES for name in (f"a{inner}", f"_{inner}{inner}", f"Z{inner}z", f"b{inner}c{inner}")]
    broken = [text for outside in OUTSIDE for text in (outside, f"{outside}a", f"a{outside}", f"a{outside}b", f"_{outside}")]
    broken += [text for space in SPACES for text in (space, f"{space}a", f"a{space}")]
    started = [f"{inner}{rest}" for inner in CONTINUES for rest in ("", "a", ":a")]
    colons = [":", ":a", "a:", "a:b", "a:b:c", "::", "a::b"]
    single = (("NMTOKEN", "NMT-1"), ("Name", "NAME-1"), ("NCName", "NCN-1"), ("ID", "ID-1"), ("IDREF", "IDREF-1"), ("ENTITY", "ENT-1"))
    for datatype, rule in single:
        note(datatype, rule, ((name, name) for name in names))
        note(datatype, rule, ["", "a b", *broken], False)
        note(datatype, rule, started if datatype == "NMTOKEN" else [text for text in started if datatype == "Name" or ":" not in text], datatype == "NMTOKEN")
        note(datatype, rule, colons, datatype in ("NMTOKEN", "Name"))
    short = names[::11]
    for datatype, rule in (("NMTOKENS", "LIST-2"), ("IDREFS", "LIST-2"), ("ENTITIES", "LIST-2")):
        lists = [" ".join(items) for count in (1, 2) for items in itertools.product(short, repeat=count)]
        note(datatype, rule, ((text, text) for text in [*lists, " ".join(short)]))
        note(datatype, "LIST-6", [""], False)
        for name in short:
            note(datatype, "LIST-4", (f" {name}", f"{name} ", f"{name}  {name}", f"{name}\t{name}", f"{name}\n{name}", f"{name}\r{name}", f" {name} {name}", f"{name}\u00a0{name}"), False)
        note(datatype, rule, (f"a {item} b" for item in broken if item.strip(" \t\r\n") == item), False)
    for datatype in ("QName", "NOTATION"):
        note(datatype, "QN-2", [*names, *(f"{prefix}:{local}" for prefix, local in itertools.product(short, repeat=2))])
        note(datatype, "QN-2", ["", ":", ":a", "a:", "a:b:c", "::", "a::b", "a: b", "a :b", "{urn:a}b", *broken], False)
        note(datatype, "QN-2", (text for inner in CONTINUES for text in (f"{inner}a", f"{inner}a:b", f"a:{inner}b")), False)
