#!/usr/bin/env node
/**
 * Compila `dibu_core.wasm` + los 5 shards por familia (`cs`, `comp`, `control`, `chem`, `math`)
 * para `wasm32-unknown-unknown`, verifica `0` imports WASM en cada módulo y genera `manifest.json`.
 *
 * Uso:
 *   node scripts/build_wasm_shards.mjs [--out dist/wasm]
 */

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const RAIZ = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const FAMILIAS = ["cs", "comp", "control", "chem", "math"];

let outDir = join(RAIZ, "dist", "wasm");
let usarWasmOpt = true;
for (let i = 2; i < process.argv.length; i++) {
  if (process.argv[i] === "--out" && process.argv[i + 1]) {
    outDir = resolve(process.argv[++i]);
  } else if (process.argv[i] === "--no-wasm-opt") {
    usarWasmOpt = false;
  }
}

let tieneWasmOpt = false;
if (usarWasmOpt) {
  try {
    execFileSync("wasm-opt", ["--version"], { stdio: "ignore" });
    tieneWasmOpt = true;
  } catch {
    tieneWasmOpt = false;
  }
}
if (tieneWasmOpt) {
  console.log("==> wasm-opt detectado: se optimizarán todos los módulos con -Oz");
}

mkdirSync(outDir, { recursive: true });
const wasmPath = join(RAIZ, "target", "wasm32-unknown-unknown", "wasm", "dibu_wasm.wasm");
const dec = new TextDecoder();

function buildWasm(features) {
  execFileSync(
    "cargo",
    [
      "build",
      "--profile",
      "wasm",
      "-p",
      "dibu-wasm",
      "--target",
      "wasm32-unknown-unknown",
      "--no-default-features",
      "--features",
      features,
    ],
    { cwd: RAIZ, stdio: "inherit" }
  );
  if (tieneWasmOpt) {
    execFileSync(
      "wasm-opt",
      [
        "-Oz",
        "--enable-bulk-memory",
        "--enable-nontrapping-float-to-int",
        "--enable-sign-ext",
        "--enable-mutable-globals",
        wasmPath,
        "-o",
        wasmPath,
      ],
      { cwd: RAIZ, stdio: "inherit" }
    );
  }
  const bytes = readFileSync(wasmPath);
  const mod = new WebAssembly.Module(bytes);
  const imports = WebAssembly.Module.imports(mod);
  if (imports.length > 0) {
    throw new Error(`El módulo (${features}) declara imports WASM prohibidos: ${JSON.stringify(imports)}`);
  }
  const inst = new WebAssembly.Instance(mod, {});
  const ex = inst.exports;
  const n = ex.dibu_types();
  const tipos = JSON.parse(dec.decode(new Uint8Array(ex.memory.buffer, ex.dibu_out_ptr(), n)));
  const hash = createHash("sha256").update(bytes).digest("hex").slice(0, 10);
  const gzipBytes = gzipSync(bytes, { level: 9 }).length;
  return { bytes, tipos, hash, gzipBytes };
}

console.log("==> Compilando dibu_core.wasm (sin familias)...");
const core = buildWasm("abi-c,coordinador");
const coreFile = `dibu_core-${core.hash}.wasm`;
writeFileSync(join(outDir, coreFile), core.bytes);
console.log(
  `✓ ${coreFile}: ${(core.bytes.length / 1024).toFixed(1)} KB crudo / ${(core.gzipBytes / 1024).toFixed(1)} KB gzip`
);

const shards = {};
const types = {};

for (const fam of FAMILIAS) {
  console.log(`==> Compilando shard ${fam}...`);
  const res = buildWasm(`abi-c,${fam}`);
  const file = `dibu_${fam}-${res.hash}.wasm`;
  writeFileSync(join(outDir, file), res.bytes);
  shards[fam] = {
    file,
    bytes: res.bytes.length,
    gzipBytes: res.gzipBytes,
    types: res.tipos.length,
  };
  for (const t of res.tipos) {
    types[t] = fam;
    types[`${fam}/${t}`] = fam;
  }
  console.log(
    `✓ ${file}: ${(res.bytes.length / 1024).toFixed(1)} KB crudo / ${(res.gzipBytes / 1024).toFixed(1)} KB gzip (${res.tipos.length} tipos)`
  );
}

const manifest = {
  core: coreFile,
  coreBytes: core.bytes.length,
  coreGzipBytes: core.gzipBytes,
  shards,
  types,
};

writeFileSync(join(outDir, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
copyFileSync(join(RAIZ, "crates", "dibu-wasm", "js", "router.mjs"), join(outDir, "router.mjs"));
console.log(`\n✓ manifest.json y router.mjs escritos en ${outDir}`);
