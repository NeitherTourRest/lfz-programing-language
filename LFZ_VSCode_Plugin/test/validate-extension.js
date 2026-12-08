'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const read = (relative) => fs.readFileSync(path.join(root, relative), 'utf8');
const readJson = (relative) => JSON.parse(read(relative));

const pkg = readJson('package.json');
assert.equal(pkg.name, 'lfz-language');
assert.ok(pkg.engines && pkg.engines.vscode, 'engines.vscode is required');
assert.equal(pkg.main, './extension.js');
assert.ok(fs.existsSync(path.join(root, 'extension.js')), 'extension.js is missing');

const language = pkg.contributes.languages.find((item) => item.id === 'lfz');
assert.ok(language, 'lfz language contribution is missing');
assert.ok(language.extensions.includes('.lfz'), '.lfz extension is missing');
assert.ok(fs.existsSync(path.join(root, language.configuration)), 'language configuration is missing');

const grammarContribution = pkg.contributes.grammars.find((item) => item.language === 'lfz');
assert.ok(grammarContribution, 'lfz grammar contribution is missing');
assert.equal(grammarContribution.scopeName, 'source.lfz');
const grammar = readJson(grammarContribution.path);
assert.equal(grammar.scopeName, 'source.lfz');
assert.ok(grammar.fileTypes.includes('lfz'));
for (const key of ['preamble', 'comments', 'strings', 'declarations', 'keywords', 'builtins', 'numbers', 'operators']) {
  assert.ok(grammar.repository[key], `grammar repository is missing ${key}`);
}

const commandIds = new Set(pkg.contributes.commands.map((item) => item.command));
for (const id of ['lfz.run', 'lfz.check', 'lfz.repl']) {
  assert.ok(commandIds.has(id), `command ${id} is missing`);
}
for (const menu of Object.values(pkg.contributes.menus)) {
  for (const item of menu) {
    assert.ok(commandIds.has(item.command), `menu references unknown command ${item.command}`);
  }
}
for (const binding of pkg.contributes.keybindings) {
  assert.ok(commandIds.has(binding.command), `keybinding references unknown command ${binding.command}`);
}

for (const snippet of pkg.contributes.snippets) {
  assert.ok(fs.existsSync(path.join(root, snippet.path)), `snippet file is missing: ${snippet.path}`);
  JSON.parse(read(snippet.path));
}

const extensionSource = read('extension.js');
for (const id of ['lfz.run', 'lfz.check', 'lfz.repl']) {
  assert.ok(extensionSource.includes(`registerCommand('${id}'`), `extension.js does not register ${id}`);
}

console.log('PASS extension manifest, grammar, snippets, menus, keybindings and command registration');
