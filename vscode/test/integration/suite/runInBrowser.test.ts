// "QB64: Run in Browser" in VS Code (spec editor/build-run, "Run in browser"). Needs QB64pe (its toolchain), the
// qb64rust binary (QB64RUST_TEST_QB64RUST) and an Emscripten SDK folder (QB64RUST_TEST_EMSDK); skipped without any
// of them. No browser is opened: the test takes the address in place of the browser and asks the server itself.
// The first build in a fresh test profile builds libqb for wasm, which takes some minutes.
import * as assert from "assert";
import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";
import { api, closeAll, compiler, open, server, setSetting, waitFor, workspace, writeFile } from "./helpers";

const emsdk = process.env.QB64RUST_TEST_EMSDK ?? "";
const TERMINAL = "QB64 Web";

/** `qb64rust.emsdkPath` is a setting of the machine, so it goes into the test instance's user settings. */
function setEmsdkPath(value: string | undefined): Thenable<void> {
    return vscode.workspace.getConfiguration("qb64rust").update("emsdkPath", value, vscode.ConfigurationTarget.Global);
}

describe("run in browser", function () {
    this.timeout(1800000);
    const opened: string[] = [];
    let realOpen: ((url: string) => Thenable<unknown>) | undefined;
    let settingsChanged = false;

    before(async function () {
        if (!compiler || !server || !emsdk) {
            console.log("    skipped: needs QB64pe, QB64RUST_TEST_QB64RUST and QB64RUST_TEST_EMSDK");
            this.skip();
        }
        settingsChanged = true;
        await setSetting("qb64rust", "buildWith", "auto");
        await setEmsdkPath(path.resolve(emsdk));
        const a = await api();
        await a.server.ready;
        // A folder that is no SDK would leave the command waiting on its message.
        const sdk = await a.browser.find();
        assert.ok(sdk.found, `QB64RUST_TEST_EMSDK=${emsdk}: ${sdk.found ? "" : sdk.reason}`);
        realOpen = a.browser.open;
        a.browser.open = (url) => {
            opened.push(url);
            return Promise.resolve();
        };
    });
    after(async () => {
        if (realOpen) {
            (await api()).browser.open = realOpen;
        }
        // Also when `before` failed after it set them: the suites after this one build with QB64pe.
        if (settingsChanged) {
            await setEmsdkPath(undefined);
            await setSetting("qb64rust", "buildWith", "qb64pe");
        }
        vscode.window.terminals.filter((t) => t.name === TERMINAL).forEach((t) => t.dispose());
    });
    afterEach(closeAll);

    it("a window program: the web folder is built, served with the two headers, and its address opened", async () => {
        const uri = writeFile("web/game.bas", 'SCREEN 13\r\nPRINT "in a page"\r\nSLEEP\r\nSYSTEM\r\n');
        await open(uri);
        const ran = await vscode.commands.executeCommand<boolean>("qb64rust.runInBrowser");
        assert.strictEqual(ran, true, "Run in Browser did not open a page");
        assert.strictEqual(opened.length, 1, opened.join(" "));
        assert.match(opened[0], /^http:\/\/127\.0\.0\.1:\d+\/$/);

        const folder = path.join(path.dirname(uri.fsPath), "build", "web");
        for (const name of ["index.html", "game.js", "game.wasm", "_headers", "qb64rust-sw.js"]) {
            assert.ok(fs.existsSync(path.join(folder, name)), `no ${name} in the web folder`);
        }
        assert.ok(
            vscode.window.terminals.some((t) => t.name === TERMINAL),
            "no QB64 Web terminal",
        );

        const page = await fetch(opened[0]);
        assert.strictEqual(page.status, 200);
        assert.strictEqual(page.headers.get("cross-origin-opener-policy"), "same-origin");
        assert.strictEqual(page.headers.get("cross-origin-embedder-policy"), "require-corp");
        assert.match(await page.text(), /game\.js/);
        const wasm = await fetch(`${opened[0]}game.wasm`);
        assert.strictEqual(wasm.status, 200);
        assert.strictEqual(wasm.headers.get("content-type"), "application/wasm");
        await wasm.arrayBuffer();
    });

    it("a second run: the address is the same, and one server runs", async () => {
        const uri = vscode.Uri.file(path.join(workspace, "web", "game.bas"));
        await open(uri);
        const ran = await vscode.commands.executeCommand<boolean>("qb64rust.runInBrowser");
        assert.strictEqual(ran, true, "the second Run in Browser did not open a page");
        assert.strictEqual(opened.length, 2, opened.join(" "));
        assert.strictEqual(opened[1], opened[0]);
        assert.strictEqual(vscode.window.terminals.filter((t) => t.name === TERMINAL).length, 1);
        assert.strictEqual((await fetch(opened[1])).status, 200);
    });

    it("closing the terminal stops the server", async () => {
        const url = opened[0];
        vscode.window.terminals.filter((t) => t.name === TERMINAL).forEach((t) => t.dispose());
        let answered = true;
        await waitFor(
            "the server to stop",
            () => {
                void fetch(url).then(
                    () => (answered = true),
                    () => (answered = false),
                );
                return !answered;
            },
            20000,
        );
    });

    it("a $CONSOLE:ONLY program: no page, so nothing is served or opened", async () => {
        const before = opened.length;
        const uri = writeFile("webconsole/tool.bas", '$CONSOLE:ONLY\r\nPRINT "no page"\r\nSYSTEM\r\n');
        await open(uri);
        const ran = await vscode.commands.executeCommand<boolean>("qb64rust.runInBrowser");
        assert.strictEqual(ran, false);
        assert.strictEqual(opened.length, before);
        assert.ok(!fs.existsSync(path.join(path.dirname(uri.fsPath), "build", "web", "index.html")), "a page for a console program");
        assert.strictEqual(vscode.window.terminals.filter((t) => t.name === TERMINAL).length, 0);
    });
});
