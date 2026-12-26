// Runs on every page the Dovetally window loads (lib.rs, initialization_script),
// so the app feels like a Windows app rather than a website in a frame.
//
// - Right-click shows no browser menu (Back, Reload, Print, Save as...), except
//   in text fields and on selected text, where Cut / Copy / Paste belong.
// - Browser shortcuts do nothing: reload, find, print, save, view source,
//   history, downloads, developer tools, back/forward with Alt+arrows.
//   Zoom keys are off in WebView2 itself (zoom_hotkeys_enabled).
//
// - The window's title bar turns light or dark with the app, whatever Windows
//   itself is set to (the app marks <html> with the class "dark").
//
// Only the browser's own action is cancelled (preventDefault). The page still
// receives every key, so the app's shortcuts (Ctrl+K search...) keep working.
(function () {
  if (window.__dovetallyNativeFeel) return;
  window.__dovetallyNativeFeel = true;

  function editable(el) {
    for (var n = el; n && n.nodeType === 1; n = n.parentElement) {
      var tag = n.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || n.isContentEditable) return true;
    }
    return false;
  }

  function hasSelection() {
    var sel = window.getSelection && window.getSelection();
    return !!sel && String(sel).trim().length > 0;
  }

  window.addEventListener(
    "contextmenu",
    function (e) {
      if (editable(e.target) || hasSelection()) return;
      e.preventDefault();
    },
    true
  );

  // Ctrl (or Cmd) + key: reload, find, find next, print, save, view source,
  // history, downloads, open file.
  var CTRL = { r: 1, f: 1, g: 1, p: 1, s: 1, u: 1, h: 1, j: 1, o: 1 };
  // Ctrl+Shift + key: hard reload, developer tools, inspect.
  var CTRL_SHIFT = { r: 1, i: 1, j: 1, c: 1 };

  window.__dovetallyBrowserKey = function (e) {
    var key = (e.key || "").toLowerCase();
    if (key === "f5" || key === "f3" || key === "f12" || key === "browserback" || key === "browserforward" || key === "browserrefresh") return true;
    if (e.altKey && (key === "arrowleft" || key === "arrowright" || key === "home")) return true;
    var ctrl = e.ctrlKey || e.metaKey;
    if (!ctrl || e.altKey) return false;
    return e.shiftKey ? !!CTRL_SHIFT[key] : !!CTRL[key];
  };

  window.addEventListener(
    "keydown",
    function (e) {
      if (window.__dovetallyBrowserKey(e)) e.preventDefault();
    },
    true
  );

  // The title bar follows the app's own light/dark switch.
  function followTheme() {
    var root = document.documentElement;
    var shown;
    function apply() {
      var theme = root.classList.contains("dark") ? "dark" : "light";
      if (theme === shown) return;
      shown = theme;
      window.__TAURI_INTERNALS__.invoke("plugin:window|set_theme", { label: "main", value: theme }).catch(function () {});
    }
    apply();
    new MutationObserver(apply).observe(root, { attributes: true, attributeFilter: ["class"] });
  }
  // Only the app: a payment page has no such class, and may not ask the window anything.
  if (location.hostname === "dovetally.com" && window.__TAURI_INTERNALS__) {
    if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", followTheme);
    else followTheme();
  }
})();
