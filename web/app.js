import init, { plan_xargs } from "./pkg/cli_xargs.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const batchBadge = document.getElementById("batchBadge");
const cmdEl = document.getElementById("cmdInput");
const maxArgsEl = document.getElementById("maxArgs");
const maxProcsEl = document.getElementById("maxProcs");
const replaceEl = document.getElementById("replaceStr");
const flag0 = document.getElementById("flag0");
const flagT = document.getElementById("flagT");
const inputEl = document.getElementById("inputText");
const mItems = document.getElementById("mItems");
const mBatches = document.getElementById("mBatches");
const mWorkers = document.getElementById("mWorkers");
let ready = false;

const PRESETS = {
  batch: { cmd: "echo processing", n: 2, p: 2, i: "", nul: false, text: 'alpha "beta gamma" delta epsilon zeta' },
  replace: { cmd: "cp {} {}.bak", n: 0, p: 4, i: "{}", nul: false, text: "file1.txt file2.txt file3.txt" },
  nul: { cmd: "rm -f", n: 1, p: 2, i: "", nul: true, text: "my file 1.log\\0my file 2.log\\0temp.tmp\\0" },
};

function run() {
  if (!ready) return;
  const res = JSON.parse(plan_xargs(
    inputEl.value,
    cmdEl.value,
    Number(maxArgsEl.value) || 0,
    Number(maxProcsEl.value) || 1,
    replaceEl.value,
    flag0.checked,
    flagT.checked,
  ));
  batchBadge.textContent = `${res.batches} batch${res.batches === 1 ? "" : "es"}`;
  mItems.textContent = String(res.items);
  mBatches.textContent = String(res.batches);
  mWorkers.textContent = String(res.workers);
  terminalEl.textContent = res.report;
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    const p = PRESETS[btn.dataset.preset];
    if (!p) return;
    cmdEl.value = p.cmd;
    maxArgsEl.value = String(p.n);
    maxProcsEl.value = String(p.p);
    replaceEl.value = p.i;
    flag0.checked = p.nul;
    inputEl.value = p.text;
    run();
  });
}
for (const el of [cmdEl, replaceEl, inputEl]) el.addEventListener("input", run);
for (const el of [maxArgsEl, maxProcsEl, flag0, flagT]) el.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
