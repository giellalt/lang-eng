This directory has tools for the people who work on the English models. They are not
part of the build. Run them from the top directory of the repository.

generate-noun-wordforms.sh, generate-prop-wordforms.sh, generate-adj-wordforms.sh and
generate-verb-wordforms.sh make a table with the forms of some words from each
continuation lexicon, and open it in the browser. To get other forms, change
morf_codes in the script. The nouns, adjectives and verbs are the ones that are
generated from Open English Wordnet, and the names are those in propernouns.lexc.

generate-noun-lemmas.sh, generate-prop-lemmas.sh, generate-adj-lemmas.sh and
generate-verb-lemmas.sh check that the models give the basic form of each word in the
stem files.

check_analysis_regressions.sh compares the analysis of the sentences in
tools/analysers/test/corpus.txt with an earlier one.

test_grammar_checker.sh, test_ospell-office_suggestions.sh and
test_voikkospell_suggestions.sh test the grammar checker and the spellers.

generate-err-testdata.sh makes test data for the spellers from the entries of the
lexicon with an +Err/ tag. English has no such entries yet, and no paradigm files in
src/fst/morphology/test. Read the result before you commit it to
tools/spellcheckers/test. The part that is the same for all languages is
giella-core/devtools/generate-err-testdata.py.

oewn2lexc makes nouns.lexc, verbs.lexc, adjectives.lexc and adverbs.lexc from Open
English Wordnet. README.md in the top directory says how. It needs Rust.

cg-pos-score counts how often the disambiguator keeps the right part of speech. It
needs Rust.
