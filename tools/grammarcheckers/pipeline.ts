import * as cg3 from "./.divvun-rt/cg3.ts";
import * as divvun from "./.divvun-rt/divvun.ts";
import * as hfst from "./.divvun-rt/hfst.ts";
import { Command, StringEntry } from "./.divvun-rt/mod.ts";

/** What the steps read, by the names in the bundle. */
const BUNDLE = {
  tokeniser: "tokeniser-gramcheck-gt-desc.pmhfst",
  whitespace: "analyser-gt-whitespace.hfst",
  mweDis: "mwe-dis.bin",
  readings: "readings.bin",
  acceptor: "acceptor.default.hfst",
  errorModel: "errmodel.default.hfst",
  disambiguator: "disambiguator.bin",
  spellings: "spellchecker.bin",
  grammar: "grammarchecker.bin",
};

/** The same in the source tree, to test a grammar without a new bundle. */
const SOURCE: typeof BUNDLE = {
  tokeniser: "@./tokeniser-gramcheck-gt-desc.pmhfst",
  whitespace: "@./analyser-gt-whitespace.hfst",
  mweDis: "@../tokenisers/mwe-dis.cg3",
  readings: "@./readings.cg3",
  acceptor: "@./acceptor.default.hfst",
  errorModel: "@./errmodel.default.hfst",
  disambiguator: "@../../src/cg3/disambiguator.cg3",
  spellings: "@./spellchecker.cg3",
  grammar: "@./grammarchecker.cg3",
};

function check(
  entry: StringEntry,
  files: typeof BUNDLE,
  variables: string[] = [],
  config?: { trace: boolean },
): Command {
  let x = hfst.tokenize("tokenize", entry, { model_path: files.tokeniser });
  x = divvun.blanktag("whitespace", x, { model_path: files.whitespace });
  for (const name of variables) {
    x = cg3.streamcmd(name, x, { key: "SETVAR" });
  }
  x = cg3.vislcg3("mwe-dis", x, { model_path: files.mweDis, config });
  x = cg3.mwesplit("mwesplit", x);
  x = cg3.vislcg3("readings", x, { model_path: files.readings });
  x = divvun.cgspell("speller", x, {
    acc_model_path: files.acceptor,
    err_model_path: files.errorModel,
  });
  x = cg3.vislcg3("disamb", x, { model_path: files.disambiguator, config });
  // -c 'style="style=formal"' turns on the notes about contractions and informal words.
  x = cg3.streamcmd("style", x, { key: "SETVAR" });
  x = cg3.vislcg3("spell-sugg-filtering", x, { model_path: files.spellings, config });
  return cg3.vislcg3("gramcheck", x, { model_path: files.grammar, config });
}

/**
 * All of the checker but its last step: the words with their readings, and a tag on each mistake.
 * A checker for a kind of English adds its own rules after this, and `divvun.suggest` at the end.
 * README.md has an example.
 *
 * @param variables Names of variables that `-c 'NAME="NAME=value"'` can set for all the rules.
 */
export function english(entry: StringEntry, variables: string[] = []): Command {
  return check(entry, BUNDLE, variables);
}

export default function engGramRelease(entry: StringEntry): Command {
  return divvun.suggest("suggestions", english(entry), {
    model_path: "generator-gramcheck-gt-norm.hfstol",
  });
}

/**
 * Dev pipeline for testing with local models.
 */
export function localTest_dev(entry: StringEntry): Command {
  return divvun.suggest("suggestions", check(entry, SOURCE), {
    model_path: "@./generator-gramcheck-gt-norm.hfstol",
  });
}

/**
 * Dev pipeline for testing with local models, with tracing.
 */
export function localTestTrace_dev(entry: StringEntry): Command {
  return divvun.suggest("suggestions", check(entry, SOURCE, [], { trace: true }), {
    model_path: "@./generator-gramcheck-gt-norm.hfstol",
  });
}
