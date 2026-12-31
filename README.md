The English morphology and tools
==========================================

[![Maturity](https://github.com/giellalt/lang-eng/raw/generated/docs-data/pkg-maturity.svg)](https://giellalt.github.io/MaturityClassification.html)
![Lemma count](https://github.com/giellalt/lang-eng/raw/generated/docs-data/fst-lemmacount.svg)
[![Speller suggestion quality](https://github.com/giellalt/lang-eng/raw/generated/docs-data/speller-suggestions.svg)](https://giellalt.github.io/lang-eng/typosreport/)
[![GitHub issues](https://img.shields.io/github/issues-raw/giellalt/lang-eng)](https://github.com/giellalt/lang-eng/issues)
[![License](https://img.shields.io/github/license/giellalt/lang-eng)](https://github.com/giellalt/lang-eng/blob/main/LICENSE)
[![Doc build](https://img.shields.io/github/actions/workflow/status/giellalt/lang-eng/docs.yml?logo=github&label=DocCI)](https://github.com/giellalt/lang-eng/actions/workflows/docs.yml)
[![Build Status](https://builds.giellalt.org/api/badge/lang-eng?logo=buildkite&label=CoreCI)](https://builds.giellalt.org/pipelines/lang-eng/builds/latest)

Download nightly / CI/CD installation packages for testing (contains the core zhfst file(s)):

[![Windows](https://img.shields.io/badge/download%40latest-Windows--bhfst-brightgreen)](https://pahkat.uit.no/main/download/speller-eng?platform=windows&channel=nightly)
[![MacOS](https://img.shields.io/badge/download%40latest-macOS--bhfst-brightgreen)](https://pahkat.uit.no/main/download/speller-eng?platform=macos&channel=nightly)
[![Mobile](https://img.shields.io/badge/download%40latest-mobile--bhfst-brightgreen)](https://pahkat.uit.no/main/download/speller-eng?platform=mobile&channel=nightly)

__NB!!__ Note that the nightly / CI/CD installation packages are not tested for language quality, and might contain regressions and errors.

This repository contains finite state source files for the English language,
for building morphological analysers, proofing tools
and dictionaries.

The repository is under the [MIT License](LICENSE). The stems that are generated from Open
English Wordnet are under the Creative Commons Attribution 4.0 International License, and the
word counts from Google Books under version 3.0 of that licence.
[NOTICE](NOTICE) has the details, and lists a few other files with their own terms.

What the analyser covers
------------------------

The nouns, verbs, adjectives and adverbs, about 136,000 of them, are generated from
[Open English Wordnet](https://en-word.net), 2026 edition. About 15,000 names of people,
places, organisations, events and books come from its 2026+ edition, which has the same
words and also names. About 12,000 more names are written by hand: given names and
surnames from many countries, places, companies, aircraft and programs. Pronouns,
determiners, prepositions, conjunctions, auxiliaries, numerals and contractions are written
by hand too, and so are words that Wordnet lacks, many from aircraft maintenance and
software.

There are three models. One lexicon has the words of both spellings, and the other two
are filtered from it:

| Model | Spelling | Analyser in `src/fst` |
|-------|----------|-----------------------|
| `en` | Accepts both. Regional words are tagged `+Area/US` or `+Area/001`. | `analyser-disamb-gt-desc` |
| `en-US` | American: *color*, *traveled* | `analyser-gt-norm_US` |
| `en-001` | International: *colour*, *travelled* | `analyser-gt-norm_001` |

`001` is the code for the whole world. `en-001` has British-style spelling, but it is not
British vocabulary: words like *truck* and *lorry* are in all models. Spelling with *-ize*
(*organize*) is in all models too; *organise* is only in `en-001`.

`analyser-gt-desc` also accepts both spellings, but leaves out the area tags and the
semantic tags.

Known limits:

- A word carries the semantic tags of all its senses, so common words have many.
- Wordnet does not say which adjectives compare with *-er* and *-est*. The lexicon has some
  forms that nobody uses, such as *bronzer*.
- Names of small places, small companies and new products are missing, and so are rare
  surnames. No list of names is complete.
- Names with `#`, such as the programming language *C#*, are missing, because `#` is a
  word boundary in the lexicon.
- At the start of a sentence, a name that is also a word is taken as the word: *Reading*
  in *Reading is a town*, *Trump* in *Trump won*.

Numbers, dates and symbols
--------------------------

The transcriptors in `src/fst/transcriptions` turn digits, abbreviations, symbols and emoji
into words, for text-to-speech, and words into digits:

| Digits | Words |
|--------|-------|
| 1,105 | *one thousand one hundred and five* |
| 21st, 3.05, 3/4 | *twenty-first*, *three point zero five*, *three quarters* |
| 1984, as a year | *nineteen eighty-four* |
| 14:30, 2 pm | *fourteen thirty*, *two p.m.* |
| 31/12, 12/31 | *the thirty-first of December*, *December thirty-first* |

From words to digits, both American and international English are accepted: *one hundred
five* and *one hundred and five*. From digits to words there is one answer, the
international one. 5/6 is *the fifth of June*, and not *May sixth*.

Spellers
--------

`./configure --enable-spellers` builds three spellers in `tools/spellcheckers`:

| File | Accepts |
|------|---------|
| `en.zhfst` | both spellings |
| `en-US.zhfst` | *color*, not *colour* |
| `en-001.zhfst` | *colour*, not *color* |

`--enable-hfst-mobile-speller` also builds `en-mobile.zhfst`, with the same words and
suggestions as `en`.

The spellers accept known words that are joined with a hyphen (*student-teacher*), but not
the parts of a common word (*out-side*). They check one word at a time, so they also accept the
frequent words and the names inside an expression: *vitro* in *in vitro*, *Angeles* in *Los
Angeles*.

`rejected-words.txt` has 50 rare words that the analysers know but the spellers reject, because they
are more often a mistake: *wether* for *whether*. Obscene words and insults are accepted, but never
suggested. They have the tag `+Use/SpellNoSugg`, which `offensive.rs` in `devtools/oewn2lexc` gives
them.

Suggestions are ranked by how common the mistake is and how frequent the word is:

- `strings.default.txt` has the common mistakes: letters that are missing, doubled or
  exchanged, and patterns such as *-ible* for *-able* and *f* for *ph*. A misspelling can have
  three of these mistakes. `editdist.default.txt` has the other letters. A misspelling with
  one of those can have two mistakes.
- `weights/google-books.tsv` has the counts of the words in books from 2000 on, from
  [Google Books Ngrams](https://storage.googleapis.com/books/ngrams/books/datasetsv3.html).
  `en-US` uses the American counts, `en-001` the British ones, and `en` both.

### How good they are

`test/typos.tsv` has 3,921 misspellings with a correction. The error model was tuned on four
fifths of them. These scores are for the other fifth:

| Speller | Accepted | Correction not in lexicon | Correction is first | In the first five | In the first ten |
|---------|---------:|--------------------------:|--------------------:|------------------:|-----------------:|
| `en`     | 220 of 740 | 2 | 79 % | 90 % | 93 % |
| `en-US`  | 212 of 740 | 19 | 80 % | 88 % | 92 % |
| `en-001` | 217 of 740 | 2 | 81 % | 91 % | 92 % |

`en` had 57 %, 77 % and 82 % before it had an English error model and word counts.

*Accepted* are misspellings that are other English words, such as *were* for *where*. A speller
does not see the sentence, so it cannot find those. The percentages are for the pairs that are
left. A suggestion takes about 6 ms, and `en.zhfst` is 4.6 MB.

Read these numbers with care. Nobody knows where the list comes from. It looks like it was made
from texts of British school children, so it has more mistakes that sound like the word, and
fewer slips of the keyboard, than the texts of adults.

These scores need a [divvunspell](https://github.com/divvun/divvunspell) from 8 October 2026 or later. An
older one does not read the settings in the archive (`config.json`), and puts the correction first
for about ten in a hundred misspellings fewer. `divvunspell --version` gives the date; 1.0.0-beta.13
without a date is too old. Take the build `dev-latest` from its releases, or:

```sh
cargo install --git https://github.com/divvun/divvunspell divvunspell-cli --features accuracy
```

`make check` tests the words in `test/accept-reject.tsv` and the suggestions in
`test/suggestions.tsv`. It also stops if the scores become worse than in `test/scores.json`. To
see the scores, or to record better ones:

```sh
cd tools/spellcheckers
cargo run --release --manifest-path ../../devtools/speller-score/Cargo.toml -- \
    --typos test/typos.tsv en.zhfst en-US.zhfst en-001.zhfst
```

`--record test/scores.json` writes the scores, and `--list wrong` lists the pairs that need
work. It never lists the fifth that is held back.

### Counting the words again

The counts are only for words that the lexicon has. After a change to the lexicon, count again:

```sh
make -C tools/spellcheckers google-books NGRAMS=/path/to/ngrams
```

The directory `ngrams` must have the 1-grams of version 20200217: the 14 files of American
English in `eng-us`, and the 4 files of British English in `eng-gb` (12 GB together):

```sh
base=https://storage.googleapis.com/books/ngrams/books/20200217
for i in $(seq -w 0 13); do
    curl --create-dirs -o ngrams/eng-us/1-000$i-of-00014.gz $base/eng-us/1-000$i-of-00014.gz
done
for i in 0 1 2 3; do
    curl --create-dirs -o ngrams/eng-gb/1-0000$i-of-00004.gz $base/eng-gb/1-0000$i-of-00004.gz
done
```

`make missing-words` with the same `NGRAMS` lists the frequent words that the lexicon lacks.

What is not there yet
---------------------

These parts build, but have no rules for English:

- syntactic functions and dependencies, `functions.cg3` and `dependency.cg3` in `src/cg3`
- hyphenation, `src/fst/syllabification/hyphenation.xfscript`
- pronunciation, `src/fst/phonetics/txt2ipa.xfscript` and `tools/tts/text2phontext.regex`
- slips on a phone keyboard: `en-mobile` has the same error model as `en`
- the grammar checker, `tools/grammarcheckers/grammarchecker.cg3`, which only reports words
  that the speller does not know

The analyser does not tag dates, years and clock times, so text-to-speech reads 1984 as a
plain number.

Changing the lexicon
--------------------

Add words to the files that are written by hand, in `src/fst/morphology/stems`:
`nouns-extra.lexc`, `verbs-extra.lexc`, `adjectives-extra.lexc`, `adverbs-extra.lexc`,
`propernouns.lexc` and `propernouns-extra.lexc`. The generator leaves out the names in
`propernouns-extra.lexc`, so give a name there all its tags, and generate the files again.

`nouns.lexc`, `verbs.lexc`, `adjectives.lexc`, `adverbs.lexc` and
`propernouns-wordnet.lexc` are generated; do not edit them. Change the generator in
`devtools/oewn2lexc` instead, which needs [Rust](https://rustup.rs). Regional spelling is
decided in its `area.rs` and `pairs.rs`, and names in `names.rs` and `instances.rs`. To
generate the files again:

```sh
curl -LO https://en-word.net/static/english-wordnet-2026-json.zip
curl -LO https://en-word.net/static/english-wordnet-2026-plus-json.zip
unzip english-wordnet-2026-json.zip -d /tmp/wordnet
unzip english-wordnet-2026-plus-json.zip -d /tmp/wordnet-plus
cd devtools/oewn2lexc
cargo run --release -- /tmp/wordnet/src/yaml /tmp/wordnet-plus/src/yaml \
    ../../src/fst/morphology
```

From the 2026+ edition it takes only the names of individuals, those with a link
`instance_hypernym`. The scientific names of animals and plants, which only that edition
has, are left out.

With `OEWN2LEXC_REPORT=report.tsv` it also writes down which words it treated differently
from Wordnet's own labels, which spellings it added, which capitalised nouns it could
not place, and which words for individuals it did not take as names.

Proofing tools and keyboards
----------------------------

Install proofing tools and [keyboards](https://github.com/giellalt/keyboard-eng)
for the English language by using the [Divvun Installer](http://divvun.no)
(some languages are only available via the nightly channel).

Download and test speller files
-------------------------------

The speller files downloadable at the top of this page (the `*.bhfst` files) can
be used with [divvunspell](https://github.com/divvun/divvunspell), to test their
performance. These files are the exact same ones as installed on users' computers
and mobile phones. Desktop and mobile speller files differ from each other in the
error model and should be tested separately — thus also two different downloads.

Documentation
-------------

Documentation can be found at:

- [Language specific documentation](https://giellalt.github.io/lang-eng/)
- [General documentation](https://giellalt.github.io/)

Core dependencies
-----------------

In order to compile and use English language morphology and
dictionaries, you need:

- an FST compiler: [HFST](https://github.com/hfst/hfst) or [Foma](https://github.com/mhulden/foma)
- [VislCG3](https://github.com/GrammarSoft/cg3) Constraint Grammar tools

To install VislCG3 and HFST, just copy/paste this into your Terminal on **macOS**:

```
curl https://apertium.projectjj.com/osx/install-nightly.sh | sudo bash
```

or terminal on **Ubuntu, Debian or Windows Subsystem for Linux**:

```
wget https://apertium.projectjj.com/apt/install-nightly.sh -O - | sudo bash
sudo apt-get install cg3 hfst
```

or terminal on **RedHat, Fedora, CentOS or Windows Subsystem for Linux**:

```
wget https://apertium.projectjj.com/rpm/install-nightly.sh -O - | sudo bash
sudo dnf install cg3 hfst
```

Alternatively, the Apertium wiki has good instructions on how to [install the dependencies for Mac
OS X](https://wiki.apertium.org/wiki/Apertium_on_Mac_OS_X) and how to [install
the dependencies on
linux](https://wiki.apertium.org/wiki/Installation_of_grammar_libraries)

Further details and dependencies are described on the GiellaLT [Getting Started](https://giellalt.github.io/infra/GettingStarted.html) pages.

Downloading
-----------

```
git clone https://github.com/giellalt/lang-eng
```

Building and installation
-------------------------

[INSTALL](https://github.com/giellalt/lang-eng/blob/main/INSTALL)
describes the GNU build system in detail, but for most users it is the usual:

```sh
./autogen.sh # This will automatically clone or check out other GiellaLT dependencies
./configure
make
(as root) make install
```

Citing
------

If you use language data from more than one GiellaLT language, consider citing
[our LREC 2022 article on whole
infra](https://aclanthology.org/2022.lrec-1.125/):

> Linda Wiechetek, Katri Hiovain-Asikainen, Inga Lill Sigga Mikkelsen,
  Sjur Moshagen, Flammie Pirinen, Trond Trosterud, and Børre Gaup. 2022.
  *Unmasking the Myth of Effortless Big Data - Making an Open Source
  Multi-lingual Infrastructure and Building Language Resources from Scratch*.
  In Proceedings of the Thirteenth Language Resources and Evaluation Conference,
  pages 1167–1177, Marseille, France. European Language Resources Association.

If you use bibtex, following is as it is on ACL anthology:

```bibtex
@inproceedings{wiechetek-etal-2022-unmasking,
    title = "Unmasking the Myth of Effortless Big Data - Making an Open Source
    Multi-lingual Infrastructure and Building Language Resources from Scratch",
    author = "Wiechetek, Linda  and
      Hiovain-Asikainen, Katri  and
      Mikkelsen, Inga Lill Sigga  and
      Moshagen, Sjur  and
      Pirinen, Flammie  and
      Trosterud, Trond  and
      Gaup, B{\o}rre",
    booktitle = "Proceedings of the Thirteenth Language Resources and Evaluation
    Conference",
    month = jun,
    year = "2022",
    address = "Marseille, France",
    publisher = "European Language Resources Association",
    url = "https://aclanthology.org/2022.lrec-1.125",
    pages = "1167--1177"
}
```

The words come from Open English Wordnet. If you use them, cite it as well:

> John P. McCrae, Alexandre Rademaker, Francis Bond, Ewa Rudnicka and Christiane
  Fellbaum. 2019. *English WordNet 2019 – An Open-Source WordNet for English*. In
  Proceedings of the 10th Global WordNet Conference (GWC 2019), Wrocław.

The word counts in the spellers come from Google Books Ngrams. If you use them, cite it as
well:

> Jean-Baptiste Michel, Yuan Kui Shen, Aviva Presser Aiden, Adrian Veres, Matthew K. Gray, et
  al. 2011. *Quantitative Analysis of Culture Using Millions of Digitized Books*. Science 331
  (6014), pages 176–182.
