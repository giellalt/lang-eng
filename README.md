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
- Names of small places, small companies and new products are missing, and so are rare
  surnames. No list of names is complete.
- Names with `#`, such as the programming language *C#*, are only in the tokenisers and the
  spellers, because `#` is a word boundary in the lexicon.
- At the start of a sentence, a name that is also a word is taken as the word: *Reading*
  in *Reading is a town*, *Trump* in *Trump won*.

### Comparison

Wordnet does not say which adjectives compare with *-er* and *-est*. In the lexicon, those of one
or two syllables do (*wronger*, *sincerest*), and so do their opposites in *un-* (*unluckiest*).
Longer adjectives, and those in *-ed*, *-ing*, *-ful*, *-less* and *-ous*, have only the forms that
Google Books has more than 250 times: *tireder*, *winningest*, *curiouser*. `adjectives.rs` in
`devtools/oewn2lexc` has the list.

*Crueller* is the international form, and *crueler* the American one. For the other adjectives in
*-l*, British books have both (*loyaller*, *loyaler*), so only the form with two *l* has an area.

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

`--enable-hfst-mobile-speller` also builds `en-mobile.zhfst`, `en-US-mobile.zhfst` and
`en-001-mobile.zhfst`. They are the same spellers in another package for phones, without
compression.

The spellers accept known words that are joined with a hyphen (*student-teacher*), but not
the parts of a common word (*out-side*), and not a pronoun or a contraction (*it-based*). Such a
word is only a suggestion if the misspelling has a hyphen itself: *cost-efective* gives
*cost-effective*, but *shouldntve* does not give *shouldn't-be*. They check one word at a time, so
they also accept the frequent words and the names inside an expression: *vitro* in *in vitro*,
*Angeles* in *Los Angeles*.

They also accept names that no lexicon can list, but never suggest them: models (*A320-200*),
versions (*v1.2.3*), files and paths (*main.rs*, */usr/bin*), identifiers in programs (*foo_bar*,
*camelCase*), options (*--verbose*) and keys (*Ctrl+C*). `tools/tokenisers/codes.xfscript` defines
them for the spellers and the tokenisers. A missing space stays a mistake: *note:this*, *page5*,
*5days*.

`rejected-words.txt` has 50 rare words that the analysers know but the spellers reject, because they
are more often a mistake: *wether* for *whether*. Obscene words and insults are accepted, but never
suggested. They have the tag `+Use/SpellNoSugg`, which `offensive.rs` in `devtools/oewn2lexc` gives
them.

Suggestions are ranked by how common the mistake is and how frequent the word is:

- `strings.default.txt` has the common mistakes: letters that are missing, doubled or
  exchanged, and patterns such as *-ible* for *-able* and *f* for *ph*. A misspelling can have
  three of these mistakes. `editdist.default.txt` has the other letters. A misspelling with
  one of those can have two mistakes.
- `keyboard.qwerty.txt` has the keys beside each letter on a QWERTY keyboard, on a computer or a
  phone. A finger can slip to one of them: *stkp* for *stop*. Other keyboards, such as AZERTY and
  QWERTZ, are not there.
- `words.wordnet.txt` has the regular form of each irregular verb and noun, with the right form:
  *drived* and *drove*, *childs* and *children*. The generator `devtools/oewn2lexc` writes it.
- `words.default.txt` has other mistakes that are whole words.
- `weights/google-books.tsv` has the counts of the words in books from 2000 on, from
  [Google Books Ngrams](https://storage.googleapis.com/books/ngrams/books/datasetsv3.html).
  `en-US` uses the American counts, `en-001` the British ones, and `en` both.

### How good they are

`test/typos.tsv` has 3,921 misspellings with a correction. The error model was tuned on four
fifths of them. These scores are for the other fifth:

| Speller | Accepted | Correction not in lexicon | Correction is first | In the first five | In the first ten |
|---------|---------:|--------------------------:|--------------------:|------------------:|-----------------:|
| `en`     | 220 of 740 | 2 | 79 % | 90 % | 92 % |
| `en-US`  | 212 of 740 | 19 | 80 % | 88 % | 91 % |
| `en-001` | 217 of 740 | 2 | 80 % | 90 % | 92 % |

`en` had 57 %, 77 % and 82 % before it had an English error model and word counts.

*Accepted* are misspellings that are other English words, such as *were* for *where*. A speller
does not see the sentence, so it cannot find those. The percentages are for the pairs that are
left. A suggestion takes about 6 ms, and `en.zhfst` is 4.9 MB.

Read these numbers with care. Nobody knows where the list comes from. It looks like it was made
from texts of British school children, so it has more mistakes that sound like the word, and
fewer slips of the keyboard, than the texts of adults.

`test/typing-slips.tsv` has 300 slips of the keyboard. `speller-score --make-slips` made them
from common words: the key beside the right one, a key too many, a letter left out or typed
twice, and two letters that change places. In the fifth that is held back, each of the three spellers
puts the right word first for 90 %, and among the first five for 98 %.

These scores need a [divvunspell](https://github.com/divvun/divvunspell) from 8 October 2026 or later. An
older one does not read the settings in the archive (`config.json`), and puts the correction first
for about ten in a hundred misspellings fewer. `divvunspell --version` gives the date; 1.0.0-beta.13
without a date is too old. Take the build `dev-latest` from its releases, or:

```sh
cargo install --git https://github.com/divvun/divvunspell divvunspell-cli --features accuracy
```

`make check` tests the words in `test/accept-reject.tsv` and the suggestions in
`test/suggestions.tsv`. It also stops if the scores become worse than in `test/scores.json` and
`test/typing-scores.json`. To see the scores, or to record better ones:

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

`make missing-words` with the same `NGRAMS` lists the frequent words that the lexicon lacks, also
if the spellers accept them as a part of an expression. `make check` stops if the analyser does not
know a word in `src/fst/test/function-words.txt`.

Grammar checker
---------------

`./configure --enable-tokenisers --enable-grammarchecker` builds a grammar checker, `bundle.drb`,
in `tools/grammarcheckers`. It needs `divvun-runtime`:

```sh
echo "The pumps is hot." | divvun-runtime run -p tools/grammarcheckers/bundle.drb
```

It is for American and international English. It reports the words that the speller does not
know, and these mistakes, nearly always with the correct form as a suggestion:

| Kind | Mistakes |
|------|----------|
| A word for a different word | *were* / *where*, *their* / *there* / *they're*, *your* / *you're*, *its* / *it's*, *whose* / *who's*, *who* / *whom*, *then* / *than*, *to* / *too*, *of* / *off*, *lose* / *loose*, *affect* / *effect*, *accept* / *except*, *quiet* / *quite*, *passed* / *past*, *whether* / *weather*, *lead* / *led*, *advice* / *advise*, *could of* |
| Agreement | *the pumps is*, *he don't*, *the train leave at six*, *the pump and the valve is*, *there is many*, *this pumps*, *two pump*, *many information*, *informations*, *a hour*, *an user*, *a FAA rule* |
| Verb forms | *can runs*, *must to go*, *to went*, *has went*, *could've went*, *is went*, *did not went*, *I seen*, *he done*, *I knowed* |
| Doubled words | *the the*. Not *had had* or *that that*. |
| Pronouns, comparison, apostrophes | *between you and I*, *him went*, *more better*, *less pumps*, *dont* |
| Marks and spaces | a space before a comma or full stop, no space after one, two spaces, a small letter at the start of a sentence |

It says nothing about style, if you do not ask for it (*Formal text*, below). These are not
mistakes for it: the passive voice, a split infinitive, *they* for one person, a sentence that
begins with *And*, *it is me*, a crew or a company that *are* late, a double negative, *likelier*
and *stupider*.

*Informations*, *equipments* and similar plurals get a mild message: some subject fields have
them.

A rule fires only where the words around the mistake are certain, because a false alarm is
worse than a mistake that nobody finds. So the checker misses many mistakes:

- a verb far from its subject, or with a clause between them: *the man who called are here*
- a verb that is also a noun, if nothing after it shows that it is the verb: *the new dean call
  meetings*. It finds *the new dean call meetings every week*.
- two subjects that can be one thing, and names: *my friend and colleague is*, *Tom and Dick is
  late*
- a word for a different word where both are possible: *the lid of the box*, *the lid off the box*
- missing words, missing commas, wrong prepositions and wrong tenses
- a sentence in which a word is not in the dictionary, often
- a small letter at the start of a paragraph, because that can be an item of a list

### Formal text

The checker can also mark contractions and informal words. They are correct English, so these
notes are off. To turn them on, set the style:

```sh
echo "It's late, and I gotta go." \
    | divvun-runtime run -p tools/grammarcheckers/bundle.drb -c 'style="style=formal"'
```

| Name | Marks | Suggests |
|------|-------|----------|
| `formal-contraction` | *don't*, *it's*, *I'd*, *shouldn't've*, *let's*, *the pump's running*, *the dog's barked all night* | The full form for the context: *it is late*, *it has gone wrong*; *I would go*, *I had gone*. Both, if it is not certain. In a question the words move: *Do you not know?* |
| `formal-informal-form` | *gonna*, *wanna*, *gotta*, *gimme*, *lemme*, *kinda*, *sorta*, *dunno*, *coulda*, *y'all*, *ain't*, *'cause*, *'til* and similar | The full form with the right verb: *I have to*, *she has to*, *he is not* |
| `formal-word` | *yeah*, *nope*, *guys*, *cops*, *ten bucks*, *asap*, *btw*, *thx*, *pls* and similar | A neutral word, if there is one |
| `formal-punctuation` | *!!*, *?!*, *???* | One mark |
| `formal-you` | *you*, *your* and *yourself*, if they mean anybody | *One*, *one's* and *oneself*, with the verb: *you never know* gives *one never knows* |

Each message starts with "Informal", and says that this is not a mistake. To turn one kind off,
write its name in the `ignore` list:

```sh
divvun-runtime run -p tools/grammarcheckers/bundle.drb -c 'style="style=formal"' \
    -c 'suggestions={"ignore":["formal-word"]}' < text.txt
```

An editor can do the same, because all the names start with `formal-`. The `.zcheck` has the
messages, but cannot turn the notes on.

After a noun or a name, the disambiguator decides what *'s* is. It is a verb if the clause has no
other one, or if what follows cannot belong to the noun: *her husband's left*, *my sister's married
a doctor*, *Tom's failed the test*, *the dog's run away*. It is the genitive in *her husband's left
hand hurts*, *the dog's run was long* and *at the doctor's in town*. A name that the lexicon has with
its *'s*, such as *Domino's*, is never a verb. If *is* and *has* are both possible, as in *the
door's closed*, the note has both. *The children's been ill* has no note.

*You* can also be the reader, and the words are the same. So there is a note only if something shows
that it means anybody: *can* or *have to*, *never* or *always*, or a clause with *if* or *when*. There
is none near *I*, *we*, *please* or *thank you*, in a question, beside a command, in the past or the
future, in a letter that starts with *Dear*, or for a group: *you all*, *both of you*, *you
engineers*. Of 1,017 sentences with *you* in the open part of Wordnet, 70 have a note. Claude judged
a fixed sample of 50 of them: in 41 it means anybody.

The notes leave these alone: the genitive (*the pump's cover*), *o'clock*, *ma'am*, names such as
*O'Brien* and *Domino's*, text in quotation marks, and code between backticks. Code in a block
between lines of three backticks is not recognised in full.

In the fifth of Open English Wordnet that was held back (*How good it is*, below), formal mode
gives these results:

- 231 of the 242 contractions have a note. Of the other 11, 10 are in quotation marks, and one is
  *Chok'd*.
- 4 of the 250 nouns and names with *'s* have a note. Two are contractions, *a man's gotta* and
  *Arthur's taking*. Two are wrong: *the Third World's teeming millions* and *the invalid's blanched
  cheeks*. These are not sentences, but `grammar-score` adds a full stop to each example, because 95
  in 100 have none. As Wordnet has them, without a full stop, they have no note. At an earlier count
  two others were wrong, *tomorrow's world* and a noun before *doubtful past*, and the rules were
  changed after that.
- All full forms in a fixed sample of 100 suggestions are right. Claude, an AI model, judged them,
  and no person has checked that.
- The flags for real mistakes are the same with the notes and without them.

Wordnet has very few informal words, so `grammar-score mistakes` also puts them in, one at a
time:

| Put in | Tried | Found | Suggestion | Wrong |
|--------|------:|------:|-----------:|------:|
| *don't* for *do not*, *it's* for *it is* | 307 | 99 % | 302 of 304 | 2 |
| *he's gone* for *he has gone*, *I'd gone* for *I had gone* | 31 | 100 % | 30 of 31 | 0 |
| *gonna*, *wanna*, *gotta*, *coulda*, *kinda*, *ain't*, *'cause*, *'til* | 124 | 99 % | 118 of 123 | 0 |
| *guys*, *cops*, *yeah*, *asap*, *btw*, *pls*, *booze*, *anyways*, *thru* | 139 | 97 % | 135 of 135 | 1 |
| *!!*, *??*, *?!* | 174 | 100 % | 174 of 174 | 0 |

Faults that are known:

- *You learn from mistakes* has no note, because nothing but the meaning shows that it is for anybody. *You
  can bet on that* has one, which is wrong.
- A full stop makes a sentence, and a sentence needs a verb. So *my father's teaching history.* has a
  note, and so has *the cat's sheathed claws.*, which is wrong if it is a title with a full stop. *An
  actor's forgetting the lines* has one without a full stop too.
- If the subject is far away, *gotta* can get the wrong verb: *many people in the world has to*.
- A quotation in straight single marks is only found if it has at most two sentences. A quotation
  mark that nobody closes hides the notes up to the end of the paragraph.

### Build on this checker

A checker for one kind of English, such as a house style or a controlled language, can use this one
as its base. `pipeline.ts` exports `english`, which is the whole checker without its last step. The
other repository adds its own rules after it, and then `divvun.suggest`. Its `pipeline.ts`:

```ts
import * as cg3 from "./.divvun-rt/cg3.ts";
import * as divvun from "./.divvun-rt/divvun.ts";
import { Command, StringEntry } from "./.divvun-rt/mod.ts";
import { english } from "./english.ts";

export default function houseStyle(entry: StringEntry): Command {
  let x = english(entry, ["text-type"]);
  x = cg3.vislcg3("house", x, { model_path: "house.bin" });
  return divvun.suggest("suggestions", x, {
    model_path: "generator-gramcheck-gt-norm.hfstol",
  });
}
```

Its rules, `house.cg3`, see the readings of each word and the tags of the mistakes found so far:

```
DELIMITERS = "<.>" "<!>" "<?>" ;
LIST MANUAL = (VAR:text-type=manual) ;
SECTION
ADD (&house-utilize) TARGET ("utilize") ;
COPY ("use" SUGGEST) EXCEPT ("utilize" SUGGEST) TARGET ("utilize" &house-utilize) ;
ADD (&house-please) TARGET ("please") IF (0 MANUAL) ;
```

`errors-house.ftl` has its messages, in the form that `errors-en.ftl` has. Build this repository
first, and then the other one:

```sh
ENGLISH=../lang-eng/tools/grammarcheckers
mkdir -p assets
cp $ENGLISH/assets/* assets/
cat $ENGLISH/errors-en.ftl errors-house.ftl > assets/errors-en.ftl
cg-comp house.cg3 assets/house.bin
ln -sf $ENGLISH/pipeline.ts english.ts
divvun-runtime bundle
```

- It needs `pipeline.ts` and all of `assets`. Only the generator can be a different one: put your
  own in `assets`, and name it in `divvun.suggest`. The files of `assets` must be copies, because
  the bundle leaves links out.
- Import `english.ts` from the same directory, by a link or a copy. An import straight from
  `../lang-eng` gives a bundle without the English steps, and no error, because each directory has
  its own list of steps.
- Do not give your files the names that are in `assets` already, such as `grammarchecker.bin`.
- The second argument of `english` names variables that are set before all the rules:
  `-c 'text-type="text-type=manual"'`. The switch for formal text works as above.

The bundle of this repository also has `english` as a second pipeline, which prints the words with
their tags. The checker stays the default one.

### How good it is

The correct text is the example sentences of Open English Wordnet, 49,920 of them. The rules were
written in two rounds, and each round held back a different fifth of the sentences. Nobody looked
at that part until the rules of the round were ready:

| Round | Held back | With a flag | For each 100 | Real mistakes in Wordnet |
|-------|----------:|------------:|-------------:|-------------------------:|
| First rules | 9,962 | 9 | 0.09 | 4 |
| All rules | 9,861 | 5 | **0.05** | 5 |

The fifth of the second round was open during the first one, so it is new only for the rules of
the second round: *I seen*, *informations*, two subjects with *and*, verbs that are also nouns,
short forms with *'ve* and *'d*, and the changes to *its*, *off*, *is went* and *the pumps is*.
In the other four fifths, 20 of 40,059 sentences have a flag, and 14 of those are real
mistakes, such as *he tried to memorizes*.

In 12,724 paragraphs of README and documentation files from open-source projects there are 52
flags, of which 47 are real mistakes. That text was read while the rules were written, so
it is not a clean test.

`tests/realistic.txt` has 40 ordinary sentences, like those in email and reports, half of them
with one mistake. They were written before the second round. The checker then found 10 of the 20
mistakes. After the round it found 18, and 20 after two faults that they showed were repaired. It
never flagged a correct one.

`grammar-score` also puts one mistake at a time into the correct sentences. These are the
results for the part that the second round held back. *Before* is the result of the first rules
on the same sentences. *Suggestion* is how often a suggestion gives the original sentence. *Wrong*
is the number of flags on other words.

| Mistake | Tried | Before | Found | Suggestion | Wrong |
|---------|------:|-------:|------:|-----------:|------:|
| were / where | 211 | 64 % | 64 % | 136 of 136 | 0 |
| their / there / they're | 400 | 64 % | 78 % | 310 of 311 | 0 |
| your / you're | 107 | 66 % | 76 % | 81 of 81 | 0 |
| its / it's | 87 | 60 % | 66 % | 57 of 57 | 0 |
| whose / who's | 8 | 25 % | 75 % | 6 of 6 | 0 |
| who / whom | 48 | 0 % | 77 % | 37 of 37 | 0 |
| then / than | 59 | 66 % | 68 % | 40 of 40 | 1 |
| to / too | 400 | 58 % | 58 % | 232 of 232 | 2 |
| of / off | 400 | 38 % | 52 % | 210 of 210 | 0 |
| lose / loose | 2 | 100 % | 100 % | 2 of 2 | 0 |
| affect / effect | 25 | 80 % | 80 % | 20 of 20 | 0 |
| accept / except | 14 | 79 % | 79 % | 11 of 11 | 0 |
| quiet / quite | 19 | 53 % | 53 % | 10 of 10 | 0 |
| passed / past | 18 | 56 % | 56 % | 10 of 10 | 0 |
| whether / weather | 31 | 94 % | 94 % | 29 of 29 | 0 |
| lead / led | 30 | 33 % | 33 % | 10 of 10 | 1 |
| advice / advise | 4 | 75 % | 75 % | 3 of 3 | 0 |
| could of | 10 | 90 % | 90 % | 9 of 9 | 0 |
| be, have, do with the subject | 400 | 50 % | 62 % | 248 of 248 | 1 |
| other verbs with the subject | 400 | 30 % | 43 % | 171 of 171 | 1 |
| two subjects with and | 9 | 0 % | 33 % | 3 of 3 | 0 |
| determiner with the noun | 400 | 74 % | 74 % | 281 of 297 | 4 |
| a, much, many with the noun | 38 | 100 % | 100 % | 37 of 38 | 0 |
| a / an | 400 | 98 % | 98 % | 391 of 391 | 1 |
| verb after can, must | 400 | 66 % | 66 % | 265 of 265 | 1 |
| verb after to | 400 | 66 % | 66 % | 262 of 263 | 0 |
| verb after have | 100 | 45 % | 45 % | 45 of 45 | 1 |
| verb after be | 186 | 35 % | 52 % | 97 of 97 | 1 |
| verb after do, did | 74 | 92 % | 89 % | 66 of 66 | 1 |
| I seen, he done | 400 | 0 % | 90 % | 351 of 362 | 6 |
| I knowed, she teached | 344 | 0 % | 99 % | 333 of 339 | 0 |
| informations, furnitures | 43 | 0 % | 72 % | 31 of 31 | 6 |
| the same word twice | 400 | 94 % | 94 % | 375 of 375 | 0 |
| I / me, he / him | 400 | 78 % | 78 % | 310 of 310 | 5 |
| more better | 43 | 74 % | 77 % | 33 of 33 | 0 |
| dont, cant | 143 | 94 % | 94 % | 134 of 134 | 4 |
| space before a mark | 400 | 99 % | 99 % | 395 of 395 | 0 |
| no space after a mark | 400 | 90 % | 90 % | 361 of 361 | 1 |
| two spaces | 400 | 99 % | 99 % | 390 of 395 | 1 |
| small letter at the start | 400 | 52 % | 52 % | 209 of 209 | 1 |

Read these numbers with care:

- The mistakes are made by a program. It cannot see that some of them are correct English too, so
  for some kinds 100 % is not possible.
- The sentences are examples from a dictionary: short, and about all subjects. Real texts have
  longer sentences, and more than one mistake in some of them.
- Some kinds are rare in Wordnet, so the numbers for them say little: *whose*, *lose*,
  *advice*, *could of*, two subjects with *and*. *Less* for *fewer* is not in the table at all,
  because the part has no *fewer*.
- *Wrong* and the false alarms do not count the words that the speller does not know. In
  Wordnet about 1 sentence in 100 has one.
- Claude, an AI model, wrote the rules and judged which flags are real mistakes. No person has checked
  that.

`make check` tests the sentences in `tools/grammarcheckers/tests`, some with a mistake and some
that are correct but look like it. To count again, get Wordnet as in *Changing the lexicon*:

```sh
cd tools/grammarcheckers
cargo build --release --manifest-path ../../devtools/grammar-score/Cargo.toml
SCORE=../../devtools/grammar-score/target/release/grammar-score
$SCORE score tests/realistic.txt
$SCORE correct --wordnet /tmp/wordnet/src/yaml --list all            # the false alarms
$SCORE mistakes --wordnet /tmp/wordnet/src/yaml --list missed        # what it does not find
$SCORE mistakes --wordnet /tmp/wordnet/src/yaml --held-out
$SCORE formal --wordnet /tmp/wordnet/src/yaml --held-out --judge 100 # the notes for formal text
```

`--sample 8000` makes this quicker. The rules are in `grammarchecker.cg3`, which explains how
they work, and those for formal text in `formal.cg3`. The messages are in `errors-en.ftl` and
`errors.source.xml`.

What is not there yet
---------------------

These parts build, but have no rules for English:

- syntactic functions and dependencies, `functions.cg3` and `dependency.cg3` in `src/cg3`
- hyphenation, `src/fst/syllabification/hyphenation.xfscript`
- pronunciation, `src/fst/phonetics/txt2ipa.xfscript` and `tools/tts/text2phontext.regex`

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
decided in its `area.rs` and `pairs.rs`, and names in `names.rs` and `instances.rs`. Wordnet also
lists some common misspellings, such as *publically*. `misspellings.rs` takes them out. To
generate the files again:

```sh
curl -LO https://en-word.net/static/english-wordnet-2026-json.zip
curl -LO https://en-word.net/static/english-wordnet-2026-plus-json.zip
unzip english-wordnet-2026-json.zip -d /tmp/wordnet
unzip english-wordnet-2026-plus-json.zip -d /tmp/wordnet-plus
cd devtools/oewn2lexc
cargo run --release -- /tmp/wordnet/src/yaml /tmp/wordnet-plus/src/yaml ../..
```

It also writes `tools/spellcheckers/words.wordnet.txt`.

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
and mobile phones. The mobile files are the same spellers in another package, so it
is enough to test one of them.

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
