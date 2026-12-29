"""The examples in the standards of XPath, and the vectors that the repository does not hold.

    python3 -I tests/corpus/import/examples.py CORPUS

The licence of W3C allows no copy of the examples in another document, and many tests of other projects are made of them.
Tests of elementpath are copies from a test suite of W3C too, whose licence is not clear. This script prints both kinds, and
the test of the expressions runs it when it has the sources.
"""

import functools
import html
import importlib
import pathlib
import re
import sys
import xml.etree.ElementTree as ElementTree

STANDARDS = ("xpath20.html", "xpath-functions-20101214.html")
SOURCES = ("elementpath", "jena", "oxsdatatypes")


def squeezed(expression):
    """An expression without what can change in a copy of it: the spaces, the kind of the quotes and the prefix `fn`."""
    return re.sub(r"\s|\bfn:", "", expression).replace("'", '"')


@functools.cache
def standards(directory):
    """The texts of the standards, which stand in a directory of the corpus, and the pieces of code in them."""
    pages = [(directory / name).read_text("utf-8") for name in STANDARDS]
    codes = [code for page in pages for code in re.findall(r"<(?:code|pre)\b[^>]*>(.*?)</(?:code|pre)>", page, re.DOTALL)]
    plain = [squeezed(html.unescape(re.sub(r"<[^>]*>", "", text))) for text in (*pages, *codes)]
    return "\0".join(plain[: len(pages)]), set(plain[len(pages) :])


def is_example(expression, directory):
    """Whether a standard has the expression, as a piece of code or, unless it is a short one, anywhere in its text."""
    text, codes = standards(directory)
    return squeezed(expression) in codes or len(squeezed(expression)) > 15 and squeezed(expression) in text


@functools.cache
def suite(directory):
    """The expressions of the W3C test suite for XPath and XQuery, which states no licence."""
    space = "{http://www.w3.org/2010/09/qt-fots-catalog}"
    files = [part.get("file") for part in ElementTree.parse(directory / "catalog.xml").getroot().iter(f"{space}test-set")]
    tests = [test for file in files for test in ElementTree.parse(directory / file).getroot().iter(f"{space}test")]
    return {squeezed("".join(test.itertext())) for test in tests}


def main(corpus):
    from vectors import Reading

    for source in SOURCES:
        module = importlib.import_module(source)
        reading = Reading(source, getattr(module, "NORMALIZES", False), pathlib.Path(corpus) / "spec")
        module.read(pathlib.Path(corpus) / source, reading)
        for line in reading.expression_lines(reading.withheld):
            print(line)


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
