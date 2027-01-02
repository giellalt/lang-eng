#!/bin/sh
# The analyser of the tokenisers must know each word in function-words.txt. The spellers accept
# more than the analysers, the parts of expressions such as "or else", so they do not show such
# a gap.

srcdir=${srcdir:-.}
analyser=../analyser-disamb-gt-desc.hfstol
if ! command -v hfst-lookup > /dev/null; then
    echo "$0: hfst-lookup is not on the PATH, skipping"
    exit 77
fi
if [ ! -r "$analyser" ]; then
    echo "$0: no analyser has been built, skipping"
    exit 77
fi

missing=$(grep -v '^#' "$srcdir/function-words.txt" | tr -s ' ' '\n' | grep . \
    | hfst-lookup -q "$analyser" 2> /dev/null \
    | awk -F'\t' '$2 ~ /\+\?$/ { print $1 }')
if [ -n "$missing" ]; then
    echo "no analysis:" $missing
    exit 1
fi
