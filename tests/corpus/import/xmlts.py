"""The W3C XML conformance suite: characters and names in documents of XML 1.0 that are well-formed or not.

It reads the tests about section 2.2, the characters, and about section 2.3 and appendix B, the names. The catalogs for XML 1.1
are left out, since their characters and names are other ones.
"""

import pathlib
import re

from vectors import Unreadable

TEST = re.compile(r"<TEST\b([^>]*)>(.*?)</TEST>", re.DOTALL)
ATTRIBUTE = re.compile(r"""([\w:]+)\s*=\s*(?:"([^"]*)"|'([^']*)')""")
NAMED = re.compile(r"<(?:!ELEMENT|!DOCTYPE|!ATTLIST|/|\?)?\s*([^\s<>/?!=\"'&;\[\]()|,*+#%]+)")
WORD = re.compile(r"[^\s<>/?=\"'&;\[\]()|,*+#%]+")
CODE = re.compile(r"(?:#x|#?0x)([0-9a-fA-F]{2,6})")
SECTIONS = re.compile(r"2\.[23](?![.\d])|B\.")
# What the `Char` production leaves out, as itself or as a reference.
NO_CHARACTER = re.compile("[^\t\n\r\x20-\ud7ff\ue000-\ufffd\U00010000-\U0010ffff]")
REFERENCE = re.compile(r"&#(?:x([0-9a-fA-F]+)|([0-9]+));")
CATALOGS = ("eduni/errata-4e/errata4e.xml", "ibm/ibm_oasis_not-wf.xml", "ibm/ibm_oasis_valid.xml", "oasis/oasis.xml", "xmltest/xmltest.xml")


def decoded(path):
    data = path.read_bytes()
    for mark, encoding in ((b"\xff\xfe", "utf-16"), (b"\xfe\xff", "utf-16"), (b"", "utf-8-sig")):
        if data.startswith(mark):
            try:
                return data.decode(encoding)
            except UnicodeDecodeError:
                raise Unreadable("the document is not in the encoding it states") from None


def read(directory, reading):
    root = directory / "xmlconf"
    for catalog in CATALOGS:
        for attributes, about in TEST.findall((root / catalog).read_text("latin-1")):
            given = {name: double or single for name, double, single in ATTRIBUTE.findall(attributes)}
            if not SECTIONS.match(given.get("SECTIONS", "")):
                continue
            try:
                if "5" not in given.get("EDITION", "5"):
                    raise Unreadable("for an edition of XML 1.0 before the fifth")
                document = decoded(pathlib.Path(root / catalog).parent / given["URI"])
                if given["SECTIONS"].startswith("2.2"):
                    characters(reading, given["ID"], document, given["TYPE"])
                    continue
                if given["TYPE"] in ("valid", "invalid"):
                    for name in NAMED.findall(document):
                        reading.literal(given["ID"], "Name", name)
                else:
                    reading.literal(given["ID"], "Name", broken(document, about), False)
            except Unreadable as reason:
                reading.skip(given["ID"], reason)


def characters(reading, test, document, kind):
    """The longest text of a well-formed document, or the only character of another one that is no `Char`."""
    if kind in ("valid", "invalid"):
        reading.literal(test, "string", max(re.findall(r"[^<>&]+", document), key=len))
        return
    codes = [int(hexadecimal, 16) if hexadecimal else int(number) for hexadecimal, number in REFERENCE.findall(document)]
    found = {*NO_CHARACTER.findall(document), *(chr(code) for code in codes if code <= 0x10FFFF and NO_CHARACTER.match(chr(code)))}
    if len(found) != 1:
        raise Unreadable("the document has no single character that is no character of XML")
    reading.literal(test, "string", found.pop(), False)


def broken(document, about):
    """The name that holds the character that the description of the test calls illegal."""
    codes = CODE.findall(about)
    if len(codes) != 1 or not re.search(r"Name|Letter|Char|Digit|Extender|Ideographic", about):
        raise Unreadable("the description names no single character of a name")
    character = chr(int(codes[0], 16))
    names = {word for word in WORD.findall(document) if character in word}
    if len(names) != 1:
        raise Unreadable("the document has no single name with the character")
    return names.pop()
