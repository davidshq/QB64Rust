// Reads the extension's settings. Every `qb64rust.*` lookup goes through here.
import * as vscode from "vscode";
import { compilerFlags } from "./compiler/buildSettings";
import { runEnvironment } from "./compiler/runEnv";
import { DEFAULT_FORMAT, FormatSettings } from "./server/protocol";

const SECTION = "qb64rust";

function settings(scope?: vscode.ConfigurationScope): vscode.WorkspaceConfiguration {
    return vscode.workspace.getConfiguration(SECTION, scope);
}

export function compilerPath(): string {
    return settings().get<string>("compilerPath", "").trim();
}

export type BuildWith = "auto" | "qb64rust" | "qb64pe";

/** `qb64rust.buildWith`: which compiler builds (design D5 of extension-vsix); anything unknown is `auto`. */
export function buildWith(uri?: vscode.Uri): BuildWith {
    const v = settings(uri).get<string>("buildWith", "auto");
    return v === "qb64rust" || v === "qb64pe" ? v : "auto";
}

export function affectsBuildWith(e: vscode.ConfigurationChangeEvent): boolean {
    return e.affectsConfiguration(`${SECTION}.buildWith`);
}

export function checkOnSave(uri: vscode.Uri): boolean {
    return settings(uri).get<boolean>("checkOnSave", true);
}

/** `qb64rust.checkWhileTyping`: the language server publishes its parse's errors as you type; when off, only a check
 * (on save, or by command) shows diagnostics. */
export function checkWhileTyping(): boolean {
    return settings().get<boolean>("checkWhileTyping", true);
}

/** Timeout for check and format runs (design D4). */
export function checkTimeoutMs(): number {
    const seconds = settings().get<number>("checkTimeoutSeconds", 30);
    return Math.max(1, seconds) * 1000;
}

export function runArguments(uri?: vscode.Uri): string {
    return settings(uri).get<string>("runArguments", "").trim();
}

export function noPrompt(uri?: vscode.Uri): boolean {
    return settings(uri).get<boolean>("noPrompt", false);
}

/** The variables Run adds to the program's environment: `qb64rust.noPrompt` and `qb64rust.run.log*`. */
export function runEnv(uri?: vscode.Uri): Record<string, string> | undefined {
    const s = settings(uri);
    return runEnvironment(noPrompt(uri), {
        level: s.get<string>("run.logLevel", "none"),
        scopes: s.get<string[]>("run.logScopes", ["qb64"]),
        handlers: s.get<string[]>("run.logHandlers", ["console"]),
        file: s.get<string>("run.logFile", ""),
    });
}

/** `qb64rust.build.*` as the `-f:` settings both compilers take (`-f:OptimizeCppProgram=true` and the others). */
export function buildFlags(uri?: vscode.Uri): string[] {
    const s = settings(uri);
    return compilerFlags({
        optimize: s.get<boolean>("build.optimize", false),
        licenseFile: s.get<boolean>("build.licenseFile", false),
        extraLinkerFlags: s.get<string>("build.extraLinkerFlags", ""),
    });
}

/** `qb64rust.build.outputFolder`: `project` (the compiler's output folder, `build` unless `qb64rust.toml` names
 * another) or `source` (next to the source, as QB64pe builds); anything unknown is `project`. */
export function outputFolder(uri?: vscode.Uri): "project" | "source" {
    return settings(uri).get<string>("build.outputFolder", "project") === "source" ? "source" : "project";
}

/** `qb64rust.run.terminal`: where Run starts the program, VS Code's terminal or a console window of its own. */
export function runTerminal(uri?: vscode.Uri): "integrated" | "external" {
    return settings(uri).get<string>("run.terminal", "integrated") === "external" ? "external" : "integrated";
}

/** `qb64rust.tabsNotice`: say so when a QB64 file shown has tabs. */
export function tabsNotice(uri?: vscode.Uri): boolean {
    return settings(uri).get<boolean>("tabsNotice", true);
}

/** "Don't Show Again" on the tabs notice: the setting off for the user. */
export function turnOffTabsNotice(): Thenable<void> {
    return settings().update("tabsNotice", false, vscode.ConfigurationTarget.Global);
}

export function affectsCompilerPath(e: vscode.ConfigurationChangeEvent): boolean {
    return e.affectsConfiguration(`${SECTION}.compilerPath`);
}

/** `qb64rust.toolchainPath`: a C++ toolchain folder of one's own (change m6-toolchain, design D6); empty means the
 * one `qb64rust toolchain path` reports. */
export function toolchainPath(): string {
    return settings().get<string>("toolchainPath", "").trim();
}

/** `qb64rust.emsdkPath`: an Emscripten SDK folder of one's own, for the browser build (change wasm-publish, design
 * D5); empty means the one `qb64rust toolchain path --target wasm` reports. */
export function emsdkPath(): string {
    return settings().get<string>("emsdkPath", "").trim();
}

/** A change after which the toolchain is looked for again: its setting, QB64pe's or the binary's. */
export function affectsToolchainPath(e: vscode.ConfigurationChangeEvent): boolean {
    return e.affectsConfiguration(`${SECTION}.toolchainPath`) || e.affectsConfiguration(`${SECTION}.compilerPath`) || e.affectsConfiguration(`${SECTION}.path`);
}

/** `qb64rust.path`: the `qb64rust` binary the language server runs from; empty means `qb64rust` on PATH. */
export function serverPath(): string {
    return settings().get<string>("path", "").trim();
}

/** `qb64rust.includeRoot` as set: where the language server and a build look up included files after the including
 * file's folder (`protocol.ts` `includeRootFor` gives the default). */
export function includeRoot(): string {
    return settings().get<string>("includeRoot", "").trim();
}

/** `qb64rust.format.*`: the layout settings of every formatter (change m5b-formatter, design D7); a value out of range
 * or unknown is the default's. */
export function formatSettings(uri?: vscode.Uri): FormatSettings {
    const s = settings(uri);
    const size = Math.round(s.get<number>("format.indentSize", DEFAULT_FORMAT.indentSize));
    const keywordCase = s.get<string>("format.keywordCase", DEFAULT_FORMAT.keywordCase);
    return {
        autoIndent: s.get<boolean>("format.autoIndent", DEFAULT_FORMAT.autoIndent),
        indentSize: size >= 1 && size <= 64 ? size : DEFAULT_FORMAT.indentSize,
        indentSubs: s.get<boolean>("format.indentSubs", DEFAULT_FORMAT.indentSubs),
        autoLayout: s.get<boolean>("format.autoLayout", DEFAULT_FORMAT.autoLayout),
        keywordCase: keywordCase === "upper" || keywordCase === "lower" ? keywordCase : "camel",
        oneStatementPerLine: s.get<boolean>("format.oneStatementPerLine", DEFAULT_FORMAT.oneStatementPerLine),
        blockIf: s.get<boolean>("format.blockIf", DEFAULT_FORMAT.blockIf),
    };
}

export function affectsFormatSettings(e: vscode.ConfigurationChangeEvent): boolean {
    return e.affectsConfiguration(`${SECTION}.format`);
}

/** The `[qb64rust]` `files.encoding`: the encoding of QB64 files nobody chose one for (cp437 by default). */
export function defaultEncoding(): string | undefined {
    return vscode.workspace.getConfiguration("files", { languageId: "qb64rust" }).get<string>("encoding");
}

/** A change that needs the language server started again (the QB64pe folder is its include root's default). */
export function affectsLanguageServer(e: vscode.ConfigurationChangeEvent): boolean {
    return (
        e.affectsConfiguration(`${SECTION}.path`) ||
        e.affectsConfiguration(`${SECTION}.compilerPath`) ||
        e.affectsConfiguration(`${SECTION}.includeRoot`) ||
        e.affectsConfiguration(`${SECTION}.checkWhileTyping`) ||
        e.affectsConfiguration("files.encoding", { languageId: "qb64rust" })
    );
}

/**
 * The encoding VS Code uses for this document's bytes (design D10). This is what the document was opened with:
 * the `[qb64rust]` default (cp437), a user or workspace override, or an encoding chosen by hand.
 */
export function documentEncoding(document: vscode.TextDocument): string {
    return document.encoding;
}

export function openCompilerPathSetting(): Thenable<unknown> {
    return vscode.commands.executeCommand("workbench.action.openSettings", `${SECTION}.compilerPath`);
}
