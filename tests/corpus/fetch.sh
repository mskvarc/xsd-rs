#!/usr/bin/env bash
#
# Downloads the sources of the test vectors and the texts of the standards, 726 MB of files, each at a pinned
# commit or version.
#
#   tests/corpus/fetch.sh DIRECTORY          downloads what is missing, then checks everything
#   tests/corpus/fetch.sh DIRECTORY check    only checks
#
# The tests that read a source find it through the environment variable XSD_CORPUS, which names the same directory.
# fetch.sha256 holds one hash for each source, over the names and the contents of its files.
set -euo pipefail

usage() {
  echo "usage: fetch.sh DIRECTORY [check]" >&2
  exit 2
}
[[ $# -ge 1 && $# -le 2 && "${2:-check}" == check ]] || usage
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
mkdir -p "$1"
corpus="$(cd "$1" && pwd)"

# Whole repositories: directory, repository, commit.
repositories="\
xsdtests w3c/xsdtests 7bc3365c65
qt3tests w3c/qt3tests 201a6e4669
rdf-tests w3c/rdf-tests d50a26826f
data-shapes w3c/data-shapes 81ce3541fe
shexTest shexSpec/shexTest 1d01117871
elementpath sissaschool/elementpath 62f1f7f586
xmlschema sissaschool/xmlschema 627c179541
rdf-xsd ruby-rdf/rdf-xsd e55b14b7f5
rdf-validate-datatype zazuko/rdf-validate-datatype aca8e82daa
rdf-literal-js rubensworks/rdf-literal.js 173852fa3e
pyxb pabigot/pyxb 5ee5ba54c9
xsdata tefra/xsdata 282a164f20
threetenbp ThreeTen/threetenbp 01754f00b5
rdflib RDFLib/rdflib d2082b06cb
jing-trang relaxng/jing-trang 263a35a5e3
libxml2 GNOME/libxml2 83ef3a4651
csvw w3c/csvw b3f461db0e
xerces-j apache/xerces-j 8de5faa788
"

# Single files: path, repository, commit, path in the repository. IANA serves only the newest language subtag registry, so
# the file comes from CLDR, which keeps a copy. Its File-Date is 2026-11-30.
files="\
xerces-c/XSValueTest.cpp apache/xerces-c 84e9231a80 tests/src/XSValueTest/XSValueTest.cpp
xerces-c/LICENSE apache/xerces-c 84e9231a80 LICENSE
jena/TestTypedLiterals.java apache/jena 4ab7c5a1f2 jena-core/src/test/java/org/apache/jena/graph/TestTypedLiterals.java
jena/TestXSDFuncOp.java apache/jena 4ab7c5a1f2 jena-arq/src/test/java/org/apache/jena/sparql/expr/TestXSDFuncOp.java
jena/TestNodeValue.java apache/jena 4ab7c5a1f2 jena-arq/src/test/java/org/apache/jena/sparql/expr/TestNodeValue.java
jena/TestCastXSD.java apache/jena 4ab7c5a1f2 jena-arq/src/test/java/org/apache/jena/sparql/expr/TestCastXSD.java
rdf4j/XMLDatatypeUtilTest.java eclipse-rdf4j/rdf4j 35f0512fce core/model/src/test/java/org/eclipse/rdf4j/model/datatypes/XMLDatatypeUtilTest.java
oxsdatatypes/date_time.rs oxigraph/oxigraph 9f49c79890 lib/oxsdatatypes/src/date_time.rs
oxsdatatypes/duration.rs oxigraph/oxigraph 9f49c79890 lib/oxsdatatypes/src/duration.rs
oxsdatatypes/decimal.rs oxigraph/oxigraph 9f49c79890 lib/oxsdatatypes/src/decimal.rs
oxsdatatypes/double.rs oxigraph/oxigraph 9f49c79890 lib/oxsdatatypes/src/double.rs
dotnet/ToTypeTests.cs dotnet/runtime fbef21b333 src/libraries/System.Private.Xml/tests/XmlConvert/ToTypeTests.cs
dotnet/XmlConvertEndOfDayTests.cs dotnet/runtime fbef21b333 src/libraries/System.Private.Xml/tests/XmlConvert/XmlConvertEndOfDayTests.cs
dotnet/VerifyNameTests1.cs dotnet/runtime fbef21b333 src/libraries/System.Private.Xml/tests/XmlConvert/VerifyNameTests1.cs
double-conversion/gay-shortest.cc google/double-conversion 68baaf3a69 test/cctest/gay-shortest.cc
double-conversion/gay-shortest-single.cc google/double-conversion 68baaf3a69 test/cctest/gay-shortest-single.cc
fxx/google-double-conversion.txt nigeltao/parse-number-fxx-test-data 55d79b184b data/google-double-conversion.txt
fxx/freetype-2-7.txt nigeltao/parse-number-fxx-test-data 55d79b184b data/freetype-2-7.txt
fxx/ibm-fpgen.txt nigeltao/parse-number-fxx-test-data 55d79b184b data/ibm-fpgen.txt
fxx/tencent-rapidjson.txt nigeltao/parse-number-fxx-test-data 55d79b184b data/tencent-rapidjson.txt
iana/language-subtag-registry unicode-org/cldr cc6eb52a00 tools/cldr-code/src/main/resources/org/unicode/cldr/util/data/language-subtag-registry
"

# Files outside a repository: path, address.
addresses="\
xmlts/xmlts20130923.tar.gz https://www.w3.org/XML/Test/xmlts20130923.tar.gz
dectest/dectest.zip https://speleotrove.com/decimal/dectest.zip
ucd/Blocks.txt https://www.unicode.org/Public/16.0.0/ucd/Blocks.txt
ucd/DerivedGeneralCategory.txt https://www.unicode.org/Public/16.0.0/ucd/extracted/DerivedGeneralCategory.txt
spec/xmlschema11-1.html https://www.w3.org/TR/2012/REC-xmlschema11-1-20120405/
spec/xmlschema11-2.html https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/
spec/xpath20.html https://www.w3.org/TR/2010/REC-xpath20-20101214/
spec/xpath-functions-20101214.html https://www.w3.org/TR/2010/REC-xpath-functions-20101214/
"

# Downloads the address $1 to the path $2, which appears only once it is complete.
download() {
  mkdir -p "$(dirname "$2")"
  curl --fail --silent --show-error --location --retry 3 --max-time 900 "$1" --output "$2.part"
  mv "$2.part" "$2"
}

# Downloads the repository $2 at the commit $3 into the directory $1.
fetch_repository() {
  local directory="${corpus}/$1"
  [[ -e "${directory}/.complete" ]] && return
  rm -rf "${directory}"
  mkdir -p "${directory}"
  download "https://codeload.github.com/$2/tar.gz/$3" "${directory}.tar.gz"
  tar -xzf "${directory}.tar.gz" -C "${directory}" --strip-components 1
  rm "${directory}.tar.gz"
  touch "${directory}/.complete"
}

fetch_file() {
  [[ -s "${corpus}/$1" ]] || download "$2" "${corpus}/$1"
}

fetch() {
  local name repository commit path address job
  local -a jobs=()
  while read -r name repository commit; do
    fetch_repository "${name}" "${repository}" "${commit}" &
    jobs+=($!)
  done < <(printf '%s' "${repositories}")
  while read -r name repository commit path; do
    fetch_file "${name}" "https://raw.githubusercontent.com/${repository}/${commit}/${path}" &
    jobs+=($!)
  done < <(printf '%s' "${files}")
  while read -r name address; do
    fetch_file "${name}" "${address}" &
    jobs+=($!)
  done < <(printf '%s' "${addresses}")
  for job in "${jobs[@]}"; do
    wait "${job}"
  done
  [[ -d "${corpus}/xmlts/xmlconf" ]] || tar -xzf "${corpus}/xmlts/xmlts20130923.tar.gz" -C "${corpus}/xmlts"
  [[ -d "${corpus}/dectest/cases" ]] || unzip -q "${corpus}/dectest/dectest.zip" -d "${corpus}/dectest/cases"
}

# The hash of the directory $1, over the sorted list of its files with the hash of each.
hash_of() {
  (cd "$1" && find . -type f ! -name .complete -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256 | shasum -a 256 | cut -c1-64)
}

check() {
  local expected name status=0
  while read -r expected name; do
    if [[ -d "${corpus}/${name}" && "$(hash_of "${corpus}/${name}")" == "${expected}" ]]; then
      echo "ok ${name}"
    else
      echo "${name} is missing or is not the pinned one" >&2
      status=1
    fi
  done < "${here}/fetch.sha256"
  return "${status}"
}

[[ $# -eq 2 ]] || fetch
check
