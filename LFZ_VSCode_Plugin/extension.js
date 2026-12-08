'use strict';

const vscode = require('vscode');
const cp = require('child_process');
const path = require('path');
const os = require('os');

let output;
let diagnostics;
const checking = new Set();

function config() {
  return vscode.workspace.getConfiguration('lfz');
}

function executable() {
  const value = config().get('executable', 'lfz');
  return typeof value === 'string' && value.trim() ? value.trim() : 'lfz';
}

function stringArray(value) {
  if (!Array.isArray(value)) return [];
  return value.filter((item) => typeof item === 'string' && item.length > 0);
}

function extraArgs() {
  return stringArray(config().get('extraArgs', []));
}

function scriptArgs() {
  return stringArray(config().get('scriptArgs', []));
}

function quoteArg(value) {
  return '"' + String(value).replace(/"/g, '\\"') + '"';
}

/**
 * PowerShell 需要调用运算符才能执行带引号的路径；cmd / POSIX shell 不需要。
 */
function shellPrefix() {
  const shell = (vscode.env.shell || '').toLowerCase();
  return shell.includes('powershell') || shell.includes('pwsh') ? '& ' : '';
}

function workspaceCwd(uri) {
  const folder = vscode.workspace.getWorkspaceFolder(uri);
  return folder ? folder.uri.fsPath : path.dirname(uri.fsPath);
}

function getOutput() {
  if (!output) {
    output = vscode.window.createOutputChannel('LFZ');
  }
  return output;
}

function reportError(error) {
  const message = error instanceof Error ? error.message : String(error);
  getOutput().appendLine(`[error] ${message}`);
  vscode.window.showErrorMessage(`LFZ: ${message}`);
}

async function resolveDocument(uri) {
  if (uri instanceof vscode.Uri) {
    return vscode.workspace.openTextDocument(uri);
  }
  const editor = vscode.window.activeTextEditor;
  if (editor && editor.document.languageId === 'lfz') {
    return editor.document;
  }
  return undefined;
}

function isLfzFile(document) {
  return document.uri.scheme === 'file' && path.extname(document.uri.fsPath).toLowerCase() === '.lfz';
}

async function ensureSaved(document) {
  if (document.isUntitled) {
    throw new Error('请先把文件保存为 .lfz 文件');
  }
  if (document.isDirty) {
    const saved = await document.save();
    if (!saved) throw new Error('文件保存失败');
  }
}

async function prepareDocument(uri, saveKey) {
  const document = await resolveDocument(uri);
  if (!document) {
    vscode.window.showWarningMessage('LFZ: 请先打开一个 .lfz 文件');
    return undefined;
  }
  if (document.isUntitled) {
    throw new Error('请先把文件保存为 .lfz 文件');
  }
  if (document.languageId !== 'lfz' || !isLfzFile(document)) {
    vscode.window.showWarningMessage('LFZ: 该命令只适用于 .lfz 文件');
    return undefined;
  }
  if (config().get(saveKey, true)) {
    await ensureSaved(document);
  } else if (document.isDirty) {
    vscode.window.showWarningMessage('LFZ: 文件有未保存的修改，将使用磁盘上的版本');
  }
  if (document.isUntitled) {
    throw new Error('请先把文件保存为 .lfz 文件');
  }
  return document;
}

async function runFile(uri) {
  try {
    const document = await prepareDocument(uri, 'saveBeforeRun');
    if (!document) return;
    const file = document.uri.fsPath;
    const args = [executable(), 'run', ...extraArgs(), file];
    const tail = scriptArgs();
    if (tail.length > 0) {
      args.push('--', ...tail);
    }
    const command = shellPrefix() + args.map(quoteArg).join(' ');
    const terminal = vscode.window.createTerminal({
      name: `LFZ · ${path.basename(file)}`,
      cwd: workspaceCwd(document.uri)
    });
    terminal.show();
    terminal.sendText(command, true);
  } catch (error) {
    reportError(error);
  }
}

function runProcess(args, cwd) {
  return new Promise((resolve, reject) => {
    const child = cp.spawn(executable(), args, { cwd, windowsHide: true });
    let stdout = '';
    let stderr = '';
    child.stdout.setEncoding('utf8');
    child.stderr.setEncoding('utf8');
    child.stdout.on('data', (chunk) => { stdout += chunk; });
    child.stderr.on('data', (chunk) => { stderr += chunk; });
    child.on('error', reject);
    child.on('close', (code) => resolve({ code, stdout, stderr }));
  });
}

function positionFromLfz(document, lineNumber, columnNumber) {
  const line = Math.min(Math.max(Number(lineNumber) - 1 || 0, 0), Math.max(document.lineCount - 1, 0));
  const text = document.lineAt(line).text;
  const target = Math.max(Number(columnNumber) - 1 || 0, 0);
  let utf16Column = 0;
  let codePoints = 0;
  for (const character of text) {
    if (codePoints >= target) break;
    utf16Column += character.length;
    codePoints += 1;
  }
  return new vscode.Position(line, Math.min(utf16Column, text.length));
}

async function checkDocument(document, options = {}) {
  const key = document.uri.toString();
  if (checking.has(key)) return;
  checking.add(key);

  const quiet = options.quiet === true;
  const outputChannel = getOutput();
  const file = document.uri.fsPath;
  const cwd = path.dirname(file);

  try {
    if (!options.skipSave && config().get('saveBeforeCheck', true)) {
      await ensureSaved(document);
    }

    outputChannel.appendLine(`[check] ${executable()} check --json ${file}`);
    const result = await runProcess(['check', '--json', file], cwd);
    const raw = result.stdout.trim();
    let payload;
    try {
      payload = raw ? JSON.parse(raw) : undefined;
    } catch {
      payload = undefined;
    }

    if (result.code === 0 && (!payload || payload.ok === true)) {
      diagnostics.delete(document.uri);
      outputChannel.appendLine('[check] OK');
      if (!quiet) {
        vscode.window.setStatusBarMessage('LFZ 语法检查通过', 3000);
      }
      return;
    }

    if (!payload) {
      const detail = (result.stderr || result.stdout || '').trim() || `退出码 ${result.code}`;
      outputChannel.appendLine(`[check] ${detail}`);
      if (!quiet) {
        vscode.window.showErrorMessage(`LFZ 语法检查失败：${detail}`);
      }
      return;
    }

    const start = positionFromLfz(document, payload.line || 1, payload.col || 1);
    const end = start.translate(0, 1);
    const label = payload.error ? `${payload.error}: ` : '';
    const diagnostic = new vscode.Diagnostic(
      new vscode.Range(start, end),
      `${label}${payload.message || '语法检查失败'}`,
      vscode.DiagnosticSeverity.Error
    );
    diagnostic.source = 'lfz';
    if (payload.error) diagnostic.code = payload.error;
    diagnostics.set(document.uri, [diagnostic]);

    outputChannel.appendLine(`[check] ${payload.error || 'error'}: ${payload.message || ''}`);
    if (result.stderr.trim()) outputChannel.appendLine(result.stderr.trim());
    if (!quiet) {
      vscode.window.showErrorMessage(
        `LFZ 语法检查失败：第 ${payload.line || 1} 行，${payload.message || '请查看问题面板'}`
      );
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    outputChannel.appendLine(`[check] 无法执行 LFZ：${message}`);
    if (!quiet) {
      vscode.window.showErrorMessage(
        `LFZ: 无法启动解释器“${executable()}”。请检查 lfz.executable 设置或 PATH。`
      );
    }
  } finally {
    checking.delete(key);
  }
}

async function checkFile(uri) {
  try {
    const document = await prepareDocument(uri, 'saveBeforeCheck');
    if (!document) return;
    await checkDocument(document);
  } catch (error) {
    reportError(error);
  }
}

function openRepl() {
  const folder = vscode.workspace.workspaceFolders && vscode.workspace.workspaceFolders[0];
  const cwd = folder ? folder.uri.fsPath : os.homedir();
  const command = shellPrefix() + [executable(), 'repl'].map(quoteArg).join(' ');
  const terminal = vscode.window.createTerminal({ name: 'LFZ REPL', cwd });
  terminal.show();
  terminal.sendText(command, true);
}

function activate(context) {
  output = vscode.window.createOutputChannel('LFZ');
  diagnostics = vscode.languages.createDiagnosticCollection('lfz');

  context.subscriptions.push(
    output,
    diagnostics,
    vscode.commands.registerCommand('lfz.run', runFile),
    vscode.commands.registerCommand('lfz.check', checkFile),
    vscode.commands.registerCommand('lfz.repl', openRepl),
    vscode.workspace.onDidSaveTextDocument((document) => {
      if (document.languageId === 'lfz' && config().get('checkOnSave', false)) {
        void checkDocument(document, { quiet: true, skipSave: true });
      }
    }),
    vscode.workspace.onDidCloseTextDocument((document) => {
      diagnostics.delete(document.uri);
    })
  );
}

function deactivate() {}

module.exports = { activate, deactivate };
