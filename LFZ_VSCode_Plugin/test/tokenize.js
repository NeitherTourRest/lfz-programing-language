'use strict';
const fs = require('fs');
const path = require('path');
const vsctm = require('vscode-textmate');
const oniguruma = require('vscode-oniguruma');

const root = path.resolve(__dirname, '..');
const grammarPath = path.join(root, 'syntaxes', 'lfz.tmLanguage.json');
const samplePath = path.join(root, 'test', 'syntax-sample.lfz');
const wasmPath = path.join(root, 'node_modules', 'vscode-oniguruma', 'release', 'onig.wasm');

const onigLib = oniguruma.loadWASM(fs.readFileSync(wasmPath).buffer).then(() => ({
  createOnigScanner(patterns) {
    return new oniguruma.OnigScanner(patterns);
  },
  createOnigString(text) {
    return new oniguruma.OnigString(text);
  }
}));

const registry = new vsctm.Registry({
  onigLib,
  loadGrammar: async (scopeName) => {
    if (scopeName !== 'source.lfz') return null;
    return JSON.parse(fs.readFileSync(grammarPath, 'utf8'));
  }
});

function hasScope(tokens, scope) {
  return tokens.some((token) =>
    token.scopes.some((value) => value === scope || value.startsWith(scope + '.'))
  );
}

(async () => {
  const grammar = await registry.loadGrammar('source.lfz');
  if (!grammar) throw new Error('grammar not loaded');
  const lines = fs.readFileSync(samplePath, 'utf8').split(/\r?\n/);
  let ruleStack = vsctm.INITIAL;
  const tokenized = [];
  for (const line of lines) {
    const result = grammar.tokenizeLine(line, ruleStack);
    tokenized.push({ line, tokens: result.tokens });
    ruleStack = result.ruleStack;
  }

  const find = (needle) => tokenized.find((entry) => entry.line.includes(needle));
  const checks = [
    ['#42', 'constant.numeric.preamble.lfz'],
    ['// 行注释', 'comment.line.double-slash.lfz'],
    ['/* 块注释', 'comment.block.lfz'],
    ['let count = 1_000', 'keyword.control.declaration.lfz'],
    ['let count = 1_000', 'variable.other.readwrite.lfz'],
    ['let count = 1_000', 'constant.numeric.integer.lfz'],
    ['let ratio = 2.5e-3', 'constant.numeric.float.lfz'],
    ['let hex = 0xFF', 'constant.numeric.hex.lfz'],
    ['let message = "hello', 'string.quoted.double.lfz'],
    ['let message = "hello', 'meta.interpolation.lfz'],
    ['let doubled = nums |> map', 'keyword.operator.pipe.lfz'],
    ['let doubled = nums |> map', 'support.function.builtin.lfz'],
    ['let doubled = nums |> map', 'keyword.operator.arrow.lfz'],
    ['struct Point', 'entity.name.type.struct.lfz'],
    ['enum Color', 'entity.name.type.enum.lfz'],
    ['fn area', 'entity.name.function.lfz'],
    ['switch Color.Red', 'keyword.control.switch.lfz'],
    ['switch Color.Red', 'variable.other.property.lfz'],
    ['case Color.Red', 'keyword.control.case.lfz'],
    [';', 'punctuation.section.debug.lfz'],
    ['var i = 0', 'keyword.control.declaration.lfz'],
    ['while i < 2', 'keyword.operator.comparison.lfz']
  ];

  let failures = 0;
  for (const [needle, scope] of checks) {
    const entry = find(needle);
    if (!entry) {
      console.log(`FAIL missing line: ${needle}`);
      failures += 1;
      continue;
    }
    if (!hasScope(entry.tokens, scope)) {
      console.log(`FAIL ${JSON.stringify(needle)} lacks ${scope}`);
      console.log(entry.tokens.map((token) => `${entry.line.slice(token.startIndex, token.endIndex)}=${token.scopes.join(' ')}`).join('\n'));
      failures += 1;
    } else {
      console.log(`PASS ${JSON.stringify(needle)} -> ${scope}`);
    }
  }
  if (failures > 0) process.exit(1);
  console.log(`PASS ${checks.length} scope checks`);
})();
