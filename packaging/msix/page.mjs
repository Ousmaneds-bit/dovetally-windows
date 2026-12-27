// The page in the open Dovetally window, through WebView2's debugging port
// (smoke-test.ps1 opens it, on the test machine only).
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
export const ask = (expression) =>
  new Promise((ok) => {
    ws.onmessage = (m) => ok(JSON.parse(m.data).result?.result?.value);
    ws.send(JSON.stringify({ id: 1, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } }));
  });
export const close = () => ws.close();
