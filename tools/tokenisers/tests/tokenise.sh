#!/bin/sh
# Compares the tokens of tokenise.input.txt, after mwe-dis.cg3 has chosen
# between one token and several, with those in tokenise.expected.txt. Each line
# there holds the tokens of a line of the input, with a | between them, and a ¶
# after an abbreviation whose full stop ends the sentence.
#
# To accept new output: ./tokenise.sh --update

srcdir=${srcdir:-.}
tools=..
tokeniser=$tools/tokeniser-disamb-gt-desc.pmhfst
[ -r "$tokeniser" ] || tokeniser=$tools/tokeniser-gramcheck-gt-desc.pmhfst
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

tokens() {
    while IFS= read -r line; do
        printf '%s\n' "$line" \
            | hfst-tokenise --giella-cg "$tokeniser" 2> /dev/null \
            | vislcg3 -g "$srcdir/$tools/mwe-dis.cg3" 2> /dev/null \
            | cg-mwesplit \
            | awk '/^"</ { if (n++) print form; form = substr($0, 3, length($0) - 4) }
                   /^\t"/ && /CLBfinal/ && form !~ /¶$/ { form = form "¶" }
                   END { print form }' \
            | paste -s -d '|' -
    done < "$srcdir/tokenise.input.txt"
}

if [ "$1" = --update ]; then
    tokens > "$srcdir/tokenise.expected.txt"
    exit
fi
tokens | diff "$srcdir/tokenise.expected.txt" -
