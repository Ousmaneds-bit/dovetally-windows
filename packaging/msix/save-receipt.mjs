// Saves a small PDF from the page the way the app saves a receipt (jsPDF: a
// blob: link with a file name, clicked), twice, and checks that both arrive
// whole in Downloads.
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { ask, close } from "./page.mjs";

const text = "BT /F1 24 Tf 20 100 Td (Dovetally test receipt) Tj ET";
const objects = [
  "<</Type/Catalog/Pages 2 0 R>>",
  "<</Type/Pages/Kids[3 0 R]/Count 1>>",
  "<</Type/Page/Parent 2 0 R/MediaBox[0 0 300 200]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>",
  `<</Length ${text.length}>>\nstream\n${text}\nendstream`,
  "<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>",
];
let pdf = "%PDF-1.4\n";
const at = objects.map((o, i) => {
  const here = pdf.length;
  pdf += `${i + 1} 0 obj\n${o}\nendobj\n`;
  return here;
});
const xref = pdf.length;
pdf += `xref\n0 6\n0000000000 65535 f \n${at.map((n) => `${String(n).padStart(10, "0")} 00000 n \n`).join("")}trailer\n<</Size 6/Root 1 0 R>>\nstartxref\n${xref}\n%%EOF`;

let failed = false;
for (const name of ["receipt-ci.pdf", "receipt-ci (1).pdf"]) {
  await ask(`(() => {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([${JSON.stringify(pdf)}], { type: "application/pdf" }));
    a.download = "receipt-ci.pdf";
    a.dispatchEvent(new MouseEvent("click"));
  })()`);
  const file = join(homedir(), "Downloads", name);
  const whole = () => existsSync(file) && readFileSync(file, "latin1") === pdf;
  for (let i = 0; i < 20 && !whole(); i += 1) await new Promise((r) => setTimeout(r, 500));
  console.log(`${name} ${whole() ? "arrived in" : "did NOT arrive in"} Downloads.`);
  failed ||= !whole();
}
close();
if (failed) process.exit(1);
