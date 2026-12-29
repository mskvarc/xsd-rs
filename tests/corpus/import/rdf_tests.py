"""The W3C RDF tests: the entailment tests about datatypes, and the casts of SPARQL 1.0 from strings."""

import re

from turtle import literals, without_comments
from vectors import Unreadable

ENTRY = re.compile(r"^<#([\w-]+)> a mf:(Positive|Negative)EntailmentTest\s*;(.*?)(?=^<#|\Z)", re.MULTILINE | re.DOTALL)
FILE = r"mf:{0}\s+<([^>]+)>"


def read(directory, reading):
    entailment(directory / "rdf/rdf11/rdf-mt", reading)
    casts(directory / "sparql/sparql10/cast", reading)
    for name in ("expr-equals", "open-world", "type-promotion"):
        for query in sorted((directory / "sparql/sparql10" / name).glob("*.rq")):
            reading.skip(f"{name}/{query.stem}", "a query over several literals, which SPARQL compares after a conversion")


def entailment(directory, reading):
    """A graph with one literal that entails, or does not entail, the same graph with another literal.

    It does exactly when both literals have the same value, so these tests are about identity and not about equality.
    """
    def graph_text(name):
        return without_comments((directory / name.group(1)).read_text("utf-8"))

    manifest = without_comments((directory / "manifest.ttl").read_text("utf-8"))
    for test, sign, body in ENTRY.findall(manifest):
        if test == "xmlsch-02-whitespace-facet-2":
            # A graph that is inconsistent because whitespace makes its literal ill-typed.
            ((datatype, literal),) = literals(without_comments((directory / re.search(FILE.format("action"), body).group(1)).read_text("utf-8")))
            reading.literal(test, datatype, literal, False)
            continue
        if not test.startswith(("datatypes-", "double-", "float-")):
            reading.skip(test, "no test of the value of a literal")
            continue
        graphs = [re.search(FILE.format(name), body) for name in ("action", "result")]
        found = [list(literals(graph_text(graph))) for graph in graphs if graph]
        recognized = re.search(r"mf:recognizedDatatypes \(([^)]*)\)", body).group(1).replace("xsd:", "").split()
        positive = sign == "Positive"
        try:
            if any(len(literal) != 1 or literal[0][0] not in [*recognized, "string"] for literal in found):
                raise Unreadable("no test of one literal against another one")
            if len(found) == 2:
                reading.relation(test, "identical" if positive else "distinct", found[0][0], found[1][0])
            elif positive and re.search(r"mf:result\s+false", body) and found[0][0][0] != "string" and "rdf-schema" not in graph_text(graphs[0]):
                # A graph with an ill-typed literal has no model, so it entails everything.
                reading.literal(test, *found[0][0], False)
            else:
                raise Unreadable("no test of one literal against another one")
        except Unreadable as reason:
            reading.skip(test, reason)


def casts(directory, reading):
    """The literals of the data are strings, and each result lists the ones that can be cast to the datatype."""
    values = dict(re.findall(r'^:(\w+) :p "([^"]*)" \.$', (directory / "data.ttl").read_text("utf-8"), re.MULTILINE))
    for query in sorted(directory.glob("cast-*.rq")):
        datatype = re.search(r"datatype\(xsd:(\w+)\(", query.read_text("utf-8")).group(1)
        results = query.with_suffix(".srx").read_text("utf-8")
        cast = re.findall(r"<uri>http://example\.org/(\w+)</uri>", results)
        for name, literal in values.items():
            reading.literal(f"{query.stem}/{name}", datatype, literal, name in cast)
