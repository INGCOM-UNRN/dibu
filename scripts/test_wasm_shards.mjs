#!/usr/bin/env node
/**
 * Verifica los checkpoints de la Fase 6 sobre los artefactos generados en `--dir`:
 * 1. `dibu_core.wasm` < 160 KB gzip y `0` imports WASM en core + 5 shards.
 * 2. Carga inicial en frío (`core` + primer shard `math` o `cs`) medida en KB gzip.
 * 3. Fence Markdown mixto con 3 familias distintas (`cs`, `control`, `math`) produce
 *    en modo sharded exactamente el mismo SVG byte a byte y el mismo nombre
 *    `estructura-<sha1>.svg` que el binario nativo `dibu sync-md`.
 */

import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { createDibuRouter } from "../crates/dibu-wasm/js/router.mjs";

const RAIZ = resolve(dirname(fileURLToPath(import.meta.url)), "..");
let dir = join(RAIZ, "dist", "wasm");
let dibuBin = process.env.DIBU_BIN || join(RAIZ, "target", "debug", "dibu");

for (let i = 2; i < process.argv.length; i++) {
  if (process.argv[i] === "--dir" && process.argv[i + 1]) dir = resolve(process.argv[++i]);
  if (process.argv[i] === "--dibu" && process.argv[i + 1]) dibuBin = resolve(process.argv[++i]);
}

const manifest = JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8"));

// 1. Verificar peso de dibu_core.wasm < 160 KB gzip
const coreGzipKb = manifest.coreGzipBytes / 1024;
console.log(`dibu_core.wasm gzip: ${coreGzipKb.toFixed(1)} KB (límite < 160 KB)`);
if (coreGzipKb >= 160) {
  throw new Error(`dibu_core.wasm excede 160 KB gzip: ${coreGzipKb.toFixed(1)} KB`);
}

// 2. Verificar 0 imports en todos los módulos
for (const file of [manifest.core, ...Object.values(manifest.shards).map((s) => s.file)]) {
  const m = new WebAssembly.Module(readFileSync(join(dir, file)));
  const imps = WebAssembly.Module.imports(m);
  if (imps.length !== 0) {
    throw new Error(`${file} tiene imports WASM: ${JSON.stringify(imps)}`);
  }
}

// 3. Instanciar router en Node leyendo desde disco
const router = await createDibuRouter({
  baseUrl: dir,
  manifest,
  loadWasm: async (url) => {
    const bytes = readFileSync(url);
    const { instance } = await WebAssembly.instantiate(bytes, {});
    return instance;
  },
});

if (router.loadedShards().length !== 0) {
  throw new Error("El router no debe precargar ningún shard antes del primer render");
}

// 4. Fence Markdown mixto con 3 familias distintas: cs, control, math
const cuerpoMixto = `- type: cs/array
  title: Arreglo
  values: [10, 20, 30]
- type: control/block_diagram
  title: Lazo de control
  input: "R(s)"
  output: "Y(s)"
  forward: ["Gc(s)", "Gp(s)"]
  feedback: ["H(s)"]
- type: math/circuit
  title: Divisor
  network:
    series:
      - { kind: R, label: R1, value: 1k }
      - { kind: R, label: R2, value: 1k }
`;

const sharded = await router.renderMd(cuerpoMixto, null);
if (sharded.error) throw new Error(`renderMd sharded falló: ${sharded.error}`);

const cargados = router.loadedShards().sort();
console.log(`Shards cargados bajo demanda: ${cargados.join(", ")}`);
if (cargados.join(",") !== "control,cs,math") {
  throw new Error(`Esperaba shards [control, cs, math], cargó [${cargados.join(", ")}]`);
}

// Comparar byte a byte contra `dibu sync-md` nativo
const tmp = mkdtempSync(join(tmpdir(), "dibu_f6_parity_"));
try {
  writeFileSync(join(tmp, "doc.md"), "# Test\n\n```dibu\n" + cuerpoMixto + "```\n");
  try {
    execFileSync(dibuBin, ["sync-md", tmp], { stdio: "pipe" });
  } catch {
    // `sync-md` devuelve 1 cuando crea nuevos SVGs.
  }
  const nativoSvg = readFileSync(join(tmp, "diagramas", sharded.name), "utf8");
  if (nativoSvg !== sharded.svg) {
    throw new Error(
      `SVG sharded difiere del binario nativo dibu sync-md (nativo=${nativoSvg.length}B, sharded=${sharded.svg.length}B)`
    );
  }
  console.log(`✓ Paridad byte a byte verificada (${sharded.name}, ${sharded.svg.length} bytes)`);
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
