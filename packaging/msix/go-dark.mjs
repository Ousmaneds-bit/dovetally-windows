// Turns the open Dovetally window's app dark, as its own switch does, and shows
// a notification, through
// WebView2's debugging port (smoke-test.ps1 opens it, on the test machine only).
const PORT = 9222;
let page;
for (let i = 0; i < 30 && !page; i += 1) {
  const pages = await fetch(`http://127.0.0.1:${PORT}/json/list`).then((r) => r.json()).catch(() => []);
  page = pages.find((p) => p.type === "page" && p.url.startsWith("https://dovetally.com/app"));
  if (!page) await new Promise((r) => setTimeout(r, 1000));
}
if (!page) throw new Error("The Dovetally page was not found on the debugging port.");
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((ok, no) => ((ws.onopen = ok), (ws.onerror = () => no(new Error("No connection to the page.")))));
const ask = (expression) =>
  new Promise((ok) => {
    ws.onmessage = (m) => ok(JSON.parse(m.data).result?.result?.value);
    ws.send(JSON.stringify({ id: 1, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } }));
  });
await ask(`localStorage.setItem("theme", "dark"); document.documentElement.classList.add("dark")`);
await new Promise((r) => setTimeout(r, 1500));
const theme = await ask(`window.__TAURI_INTERNALS__.invoke("plugin:window|theme", { label: "main" }).catch((e) => "refused: " + e)`);
console.log(`The window's title bar is ${theme}.`);
// Then a notification with an avatar, as the web app sends one (src/toast.rs).
const toast = await ask(`(async () => {
  const c = Object.assign(document.createElement("canvas"), { width: 192, height: 192 }), g = c.getContext("2d");
  g.fillStyle = "#075E54"; g.fillRect(0, 0, 192, 192);
  g.fillStyle = "#fff"; g.font = "600 96px Segoe UI"; g.textAlign = "center"; g.fillText("D", 96, 130);
  return window.__TAURI_INTERNALS__
    .invoke("show_toast", { title: "Your file has been read", body: "3 products are ready to add.", href: "/tasks", picture: c.toDataURL("image/png") })
    .then(() => "shown", (e) => "refused: " + e);
})()`);
console.log(`The notification was ${toast}.`);
ws.close();
if (theme !== "dark" || toast !== "shown") process.exit(1);
