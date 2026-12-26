// node --test src-tauri/native_feel.test.mjs
// Runs src/native_feel.js against a minimal window and checks what it blocks.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

function load(selection = "") {
  const listeners = {};
  const window = {
    addEventListener: (type, fn) => ((listeners[type] ??= []).push(fn)),
    getSelection: () => ({ toString: () => selection }),
  };
  vm.runInNewContext(readFileSync(new URL("./src/native_feel.js", import.meta.url), "utf8"), { window, location: { hostname: "example.com" } });
  const fire = (type, event) => {
    let prevented = false;
    for (const fn of listeners[type] ?? []) fn({ ...event, preventDefault: () => (prevented = true) });
    return prevented;
  };
  return { window, fire };
}

const el = (tagName, extra = {}) => ({ nodeType: 1, tagName, parentElement: null, isContentEditable: false, ...extra });

test("right-click shows no browser menu on the page", () => {
  const { fire } = load();
  assert.equal(fire("contextmenu", { target: el("DIV") }), true);
  assert.equal(fire("contextmenu", { target: el("IMG") }), true);
});

test("right-click keeps Cut/Copy/Paste in text fields and on selected text", () => {
  const { fire } = load();
  assert.equal(fire("contextmenu", { target: el("INPUT") }), false);
  assert.equal(fire("contextmenu", { target: el("TEXTAREA") }), false);
  const span = el("SPAN", { parentElement: el("DIV", { isContentEditable: true }) });
  assert.equal(fire("contextmenu", { target: span }), false);
  assert.equal(load("Invoice 1042").fire("contextmenu", { target: el("P") }), false);
});

test("browser shortcuts are cancelled", () => {
  const { fire } = load();
  const blocked = [
    { key: "F5" },
    { key: "r", ctrlKey: true },
    { key: "R", ctrlKey: true, shiftKey: true },
    { key: "p", ctrlKey: true },
    { key: "f", ctrlKey: true },
    { key: "s", ctrlKey: true },
    { key: "u", ctrlKey: true },
    { key: "I", ctrlKey: true, shiftKey: true },
    { key: "F12" },
    { key: "ArrowLeft", altKey: true },
  ];
  for (const k of blocked) assert.equal(fire("keydown", k), true, JSON.stringify(k));
});

test("typing, editing and the app's own shortcuts are untouched", () => {
  const { fire } = load();
  const allowed = [
    { key: "a" },
    { key: "R", shiftKey: true }, // a capital R
    { key: "c", ctrlKey: true },
    { key: "v", ctrlKey: true },
    { key: "x", ctrlKey: true },
    { key: "z", ctrlKey: true },
    { key: "a", ctrlKey: true },
    { key: "k", ctrlKey: true }, // the app's search
    { key: "Enter" },
    { key: "ArrowLeft" },
    { key: "r", ctrlKey: true, altKey: true }, // AltGr combinations on some keyboards
  ];
  for (const k of allowed) assert.equal(fire("keydown", k), false, JSON.stringify(k));
});

test("the title bar follows the app's light and dark, and only the app's", () => {
  const run = (hostname) => {
    const asked = [];
    let changed;
    let dark = false;
    const window = {
      addEventListener() {},
      __TAURI_INTERNALS__: { invoke: (cmd, args) => (asked.push([cmd, args.label, args.value]), Promise.resolve()) },
    };
    const document = { readyState: "complete", documentElement: { classList: { contains: () => dark } } };
    class MutationObserver {
      constructor(fn) {
        changed = fn;
      }
      observe() {}
    }
    vm.runInNewContext(readFileSync(new URL("./src/native_feel.js", import.meta.url), "utf8"), { window, document, location: { hostname }, MutationObserver });
    return { asked, set: (value) => ((dark = value), changed?.()) };
  };
  const app = run("dovetally.com");
  app.set(true);
  app.set(true); // another class changed: nothing to ask
  app.set(false);
  assert.deepEqual(app.asked.map((a) => a[2]), ["light", "dark", "light"]);
  assert.deepEqual(app.asked[0].slice(0, 2), ["plugin:window|set_theme", "main"]);
  assert.deepEqual(run("checkout.freemius.com").asked, []);
});
