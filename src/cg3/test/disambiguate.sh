#!/bin/sh
# Compares the readings that the disambiguator leaves for the sentences in
# disambiguate.input.txt with those in disambiguate.expected.txt: for each
# word its form, lemma and tags, with a | between readings. Semantic tags are
# left out.
#
# To accept new output, after reading it: ./disambiguate.sh --update

srcdir=${srcdir:-.}
tokenisers=../../../tools/tokenisers
tokeniser=$tokenisers/tokeniser-disamb-gt-desc.pmhfst
[ -r "$tokeniser" ] || tokeniser=$tokenisers/tokeniser-gramcheck-gt-desc.pmhfst
for tool in hfst-tokenise vislcg3 cg-mwesplit; do
    if ! command -v "$tool" > /dev/null; then
        echo "$0: $tool is not on the PATH, skipping"
        exit 77
    fi
done
if [ ! -r "$tokeniser" ]; then
    echo "$0: no tokeniser has been built, skipping"
    exit 77
fi

readings() {
    while IFS= read -r line; do
        printf '# %s\n' "$line"
        printf '%s\n' "$line" \
            | hfst-tokenise --giella-cg "$tokeniser" 2> /dev/null \
            | vislcg3 -g "$srcdir/$tokenisers/mwe-dis.cg3" 2> /dev/null \
            | cg-mwesplit \
            | vislcg3 -g "$srcdir/../disambiguator.cg3" 2> /dev/null \
            | awk '
                function flush() { if (form != "") print form "\t" readings }
                /^"</ { flush(); form = $0; gsub(/^"<|>"$/, "", form); readings = ""; next }
                /^\t"/ {
                    sub(/^\t/, "")
                    gsub(/ (Sem|Area)\/[^ ]*| <W:[^>]*>/, "")
                    readings = readings (readings == "" ? "" : " | ") $0
                }
                END { flush() }'
    done < "$srcdir/disambiguate.input.txt"
}

if [ "$1" = --update ]; then
    readings > "$srcdir/disambiguate.expected.txt"
    exit
fi
readings | diff "$srcdir/disambiguate.expected.txt" -
