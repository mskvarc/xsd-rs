"""Reads sources of test vectors and writes the vectors.

    python3 -I tests/corpus/import/run.py CORPUS OUTPUT [SOURCE...]

CORPUS is the directory that fetch.sh fills. For each source, OUTPUT gets vectors/SOURCE.jsonl and unread/SOURCE.txt, which
lists the rows of the source that are no vector, each with the reason. A source with expressions of XPath also gets
expressions/SOURCE.jsonl. Without a SOURCE it takes every one that sources.md marks as stored, and `tests/corpus` is the OUTPUT
that updates them.

Every source has a module of its own beside this file, with a function `read(directory, reading)`.
"""

import importlib
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE))
sys.set_int_max_str_digits(0)

from vectors import Reading  # noqa: E402


def stored():
    """The sources whose vectors are in the repository, by the table of sources.md."""
    rows = [line.strip("| \n").split(" | ") for line in (HERE.parent / "sources.md").read_text("utf-8").splitlines()]
    return [row[0].strip("`") for row in rows if row[-1] == "yes"]


def write(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(f"{line}\n" for line in lines), "utf-8", newline="\n")


def main(corpus, output, *sources):
    for source in sources or stored():
        module = importlib.import_module(source.replace("-", "_"))
        reading = Reading(source, getattr(module, "NORMALIZES", False), pathlib.Path(corpus) / "spec")
        module.read(pathlib.Path(corpus) / source, reading)
        write(pathlib.Path(output) / "vectors" / f"{source}.jsonl", reading.lines())
        if reading.expressions:
            write(pathlib.Path(output) / "expressions" / f"{source}.jsonl", reading.expression_lines(reading.expressions))
        write(pathlib.Path(output) / "unread" / f"{source}.txt", (f"{test}\t{reason}" for test, reason in reading.unread))
        vectors = f"{len(reading.vectors)} vectors and {len(reading.expressions)} expressions"
        print(f"{source}: {vectors} from {len(reading.read())} rows, {len(reading.unread)} rows not read")


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    main(*sys.argv[1:])
