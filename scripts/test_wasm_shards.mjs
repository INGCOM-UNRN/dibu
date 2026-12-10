#!/usr/bin/env node
/**
 * Verifica los checkpoints de la Fase 6 sobre los artefactos generados en `--dir`:
 * 1. `dibu_core.wasm` < 160 KB gzip y `0` imports WASM en core + 5 shards.
 * 2. Carga diferida exclusiva de las familias usadas en un fence mixto de 3 dominios
 *    (`cs`, `control`, `math`) y paridad byte a byte contra `dibu sync-md` y/o
 *    el módulo WASM monolítico (`--monolithic`).
 * 3. Composición Fase 5 (`defaults`, `defs`, `$ref`, `extends`, `fromModel`) con
 *    paridad de SVG y nombre canónico `estructura-<sha1>.svg`.
 * 4. Validación multi-shard con `crossWarnings` de integridad referencial y render con theme `"dark"`.
 */

import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { createDibuRouter, wrapWasmInstance } from "../crates/dibu-wasm/js/router.mjs";

const RAIZ = resolve(dirname(fileURLToPath(import.meta.url)), "..");
let dir = join(RAIZ, "dist", "wasm");
let dibuBin = process.env.DIBU_BIN || join(RAIZ, "target", "debug", "dibu");
let monolithicPath = null;
let skipNative = false;

for (let i = 2; i < process.argv.length; i++) {
  if (process.argv[i] === "--dir" && process.argv[i + 1]) dir = resolve(process.argv[++i]);
  if (process.argv[i] === "--dibu" && process.argv[i + 1]) dibuBin = resolve(process.argv[++i]);
  if (process.argv[i] === "--monolithic" && process.argv[i + 1]) {
    monolithicPath = resolve(process.argv[++i]);
  }
  if (process.argv[i] === "--no-native") skipNative = true;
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

// Instancia monolítica opcional para verificar paridad directa en CI sin compilar dibu-cli
let mono = null;
if (monolithicPath) {
  const m = new WebAssembly.Module(readFileSync(monolithicPath));
  mono = wrapWasmInstance(new WebAssembly.Instance(m, {}));
}

function monoRenderMd(cuerpo, theme = null) {
  const ex = mono.exports;
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  const payload = JSON.stringify({ text: cuerpo, theme });
  const bytes = enc.encode(payload);
  const ptr = ex.dibu_alloc(bytes.length);
  new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
  const len = ex.dibu_render_md_theme(ptr, bytes.length);
  const outPtr = ex.dibu_out_ptr();
  return JSON.parse(dec.decode(new Uint8Array(ex.memory.buffer, outPtr, len)));
}

function verificarContraNativo(cuerpo, esperado, etiqueta) {
  if (skipNative || !existsSync(dibuBin)) return;
  const tmp = mkdtempSync(join(tmpdir(), "dibu_f6_parity_"));
  try {
    writeFileSync(join(tmp, "doc.md"), "# Test\n\n```dibu\n" + cuerpo + "```\n");
    try {
      execFileSync(dibuBin, ["sync-md", tmp], { stdio: "pipe" });
    } catch {
      // `sync-md` devuelve 1 cuando crea nuevos SVGs.
    }
    const ruta = join(tmp, "diagramas", esperado.name);
    if (!existsSync(ruta)) {
      throw new Error(`[${etiqueta}] dibu sync-md no generó ${esperado.name} (nombre canónico distinto)`);
    }
    const nativoSvg = readFileSync(ruta, "utf8");
    if (nativoSvg !== esperado.svg) {
      throw new Error(
        `[${etiqueta}] SVG sharded difiere de dibu sync-md (nativo=${nativoSvg.length}B, sharded=${esperado.svg.length}B)`
      );
    }
    console.log(`✓ [${etiqueta}] Paridad byte a byte vs dibu sync-md (${esperado.name}, ${esperado.svg.length} bytes)`);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

function verificarContraMonolitico(cuerpo, esperado, etiqueta) {
  if (!mono) return;
  const res = monoRenderMd(cuerpo, null);
  if (res.error) throw new Error(`[${etiqueta}] monolítico falló: ${res.error}`);
  if (res.name !== esperado.name) {
    throw new Error(`[${etiqueta}] nombre difiere: mono=${res.name} vs sharded=${esperado.name}`);
  }
  if (res.svg !== esperado.svg) {
    throw new Error(
      `[${etiqueta}] SVG difiere vs monolítico (mono=${res.svg.length}B, sharded=${esperado.svg.length}B)`
    );
  }
  console.log(`✓ [${etiqueta}] Paridad byte a byte vs monolítico (${esperado.name}, ${esperado.svg.length} bytes)`);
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
verificarContraNativo(cuerpoMixto, sharded, "mixto-3-familias");
verificarContraMonolitico(cuerpoMixto, sharded, "mixto-3-familias");

// 5. Composición Fase 5 (defs + $ref + extends + fromModel) con paridad de SVG y nombre canónico
const cuerpoFase5 = `defaults:
  theme: ink
defs:
  datos: [5, 10, 15]
  lazo:
    title: Lazo Maestro
    controller: { label: "PI" }
    plant: { num: [1], den: [1, 1], label: "1/(s+1)" }
    sensor: { label: "H(s)" }
blocks:
  - id: base_arr
    type: cs/array
    title: Vector Base
    values:
      $ref: "#/defs/datos"
  - id: vista_lazo
    type: control/block_diagram
    fromModel: "#/defs/lazo"
`;

const resF5 = await router.renderMd(cuerpoFase5, null);
if (resF5.error) throw new Error(`renderMd Fase 5 falló: ${resF5.error}`);
verificarContraNativo(cuerpoFase5, resF5, "composicion-fromModel");
verificarContraMonolitico(cuerpoFase5, resF5, "composicion-fromModel");

// 6. Render con theme "dark" y validación multi-shard con crossWarnings
const resDark = await router.render(cuerpoMixto, "dark");
if (resDark.error || !resDark.blocks || resDark.blocks.length !== 3 || resDark.blocks.some((b) => b.error)) {
  throw new Error(`render con theme dark falló: ${JSON.stringify(resDark)}`);
}
console.log(`✓ Render multi-shard con theme "dark" (${resDark.blocks.length} bloques)`);

const yamlIntegridad = `defs:
  planta:
    instruments:
      - { tag: PSHH-051, sil: 2, voting: 2oo3 }
blocks:
  - type: cs/array
    values: [1, 2]
  - type: control/cause_effect
    causes:
      - { id: PSHH-051, tag: PSHH-051, sil: 1 }
      - { id: PSHH-999, tag: PSHH-999 }
    effects:
      - { id: SDV-101 }
    matrix: []
`;
const val = await router.validate(yamlIntegridad);
if (val.error) throw new Error(`validate falló: ${val.error}`);
if (!val.crossWarnings || val.crossWarnings.length === 0) {
  throw new Error(`validate multi-shard no devolvió crossWarnings esperados: ${JSON.stringify(val)}`);
}
console.log(`✓ Validación multi-shard con integridad referencial (${val.crossWarnings.length} crossWarnings)`);
