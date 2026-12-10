/**
 * Cliente JS unificado para carga perezosa de shards WebAssembly de `dibu`
 * (compartido por `dibu-web` y `dibu-myst`).
 *
 * Flujo:
 * 1. Carga inicialmente sólo `manifest.json` + `dibu_core-<hash>.wasm`.
 * 2. Expande `defaults`/`defs`/`$ref`/`extends` en `dibu_core.wasm` (`dibu_expand`).
 * 3. Carga en paralelo únicamente los shards de las familias requeridas (cacheándolos en un `Map`).
 * 4. Renderiza cada bloque en su shard (`dibu_render_theme`) y apila los SVGs con `dibu_stack`
 *    en `dibu_core.wasm`.
 */

const enc = new TextEncoder();
const dec = new TextDecoder();

/** Envuelve una instancia WASM C-ABI de `dibu` con llamadas JS seguras. */
export function wrapWasmInstance(instance) {
  const ex = instance.exports;

  function callNoArg(fnName) {
    const len = ex[fnName]();
    const ptr = ex.dibu_out_ptr();
    return JSON.parse(dec.decode(new Uint8Array(ex.memory.buffer, ptr, len)));
  }

  function callWithText(fnName, text, ...extraArgs) {
    const bytes = enc.encode(text);
    const ptr = ex.dibu_alloc(bytes.length);
    new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
    const len = ex[fnName](ptr, bytes.length, ...extraArgs);
    const outPtr = ex.dibu_out_ptr();
    return JSON.parse(dec.decode(new Uint8Array(ex.memory.buffer, outPtr, len)));
  }

  return {
    exports: ex,
    types: () => callNoArg("dibu_types"),
    themes: () => callNoArg("dibu_themes"),
    parse: (text) => callWithText("dibu_parse", text),
    expand: (text) => callWithText("dibu_expand", text),
    validate: (text) => callWithText("dibu_validate", text),
    stack: (svgs) => callWithText("dibu_stack", JSON.stringify(svgs)),
    renderTheme: (text, theme = null) =>
      callWithText("dibu_render_theme", JSON.stringify({ text, theme })),
  };
}

async function defaultLoadWasm(url) {
  if (typeof WebAssembly.instantiateStreaming === "function" && typeof fetch === "function") {
    const res = await fetch(url);
    if (!res.ok) throw new Error(`HTTP ${res.status} al cargar ${url}`);
    const { instance } = await WebAssembly.instantiateStreaming(res, {});
    return instance;
  }
  const res = await fetch(url);
  if (!res.ok) throw new Error(`HTTP ${res.status} al cargar ${url}`);
  const bytes = await res.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  return instance;
}

/**
 * Crea un router multi-shard de `dibu`.
 * @param {object} opts
 * @param {string} [opts.baseUrl="./"] Base URL donde viven `manifest.json` y los `.wasm`.
 * @param {object} [opts.manifest] Manifest ya cargado (opcional; si falta, se pide a `baseUrl/manifest.json`).
 * @param {(url: string) => Promise<WebAssembly.Instance>} [opts.loadWasm] Cargador custom (útil en Node/tests).
 */
export async function createDibuRouter({ baseUrl = "./", manifest = null, loadWasm = defaultLoadWasm } = {}) {
  const base = baseUrl.endsWith("/") ? baseUrl : `${baseUrl}/`;
  const man = manifest ?? (await (await fetch(`${base}manifest.json`)).json());
  const core = wrapWasmInstance(await loadWasm(`${base}${man.core}`));
  const shards = new Map();
  const pending = new Map();

  async function getShard(family) {
    if (shards.has(family)) return shards.get(family);
    if (pending.has(family)) return pending.get(family);
    const info = man.shards[family];
    if (!info) throw new Error(`Familia WASM desconocida: ${family}`);
    const p = loadWasm(`${base}${info.file}`).then((inst) => {
      const wrapped = wrapWasmInstance(inst);
      shards.set(family, wrapped);
      pending.delete(family);
      return wrapped;
    });
    pending.set(family, p);
    return p;
  }

  function familyOf(typeName) {
    return man.types[typeName] ?? null;
  }

  function blockPayload(block, defs) {
    if (block.fromModel && defs) {
      return JSON.stringify({ defs, blocks: [block] });
    }
    return JSON.stringify(block);
  }

  /**
   * Expande el documento en `dibu_core.wasm`, carga los shards requeridos en paralelo
   * y materializa cualquier bloque con `fromModel` en su shard correspondiente,
   * recalculando el `name` canónico cuando hubo proyecciones.
   */
  async function expandFull(text) {
    const exp = core.expand(text);
    if (exp.error) return exp;
    const families = [...new Set(exp.blocks.map((b) => familyOf(b.type)).filter(Boolean))];
    await Promise.all(families.map(getShard));

    const tieneFromModel = exp.blocks.some((b) => b && typeof b === "object" && "fromModel" in b);
    if (!tieneFromModel) return exp;

    const resolved = [];
    for (const b of exp.blocks) {
      if (b && typeof b === "object" && "fromModel" in b) {
        const fam = familyOf(b.type);
        if (!fam) {
          resolved.push(b);
          continue;
        }
        const shard = shards.get(fam);
        const sub = shard.expand(blockPayload(b, exp.defs));
        if (sub.error) return sub;
        resolved.push(...sub.blocks);
      } else {
        resolved.push(b);
      }
    }
    const recomputed = core.expand(JSON.stringify({ defs: exp.defs ?? {}, blocks: resolved }));
    const name = recomputed.error ? exp.name : recomputed.name;
    return {
      blocks: resolved,
      name,
      ...(exp.defs ? { defs: exp.defs } : {}),
    };
  }

  function renderExpandedBlocks(blocks, theme) {
    const outBlocks = [];
    for (const b of blocks) {
      const tipo = b.type ?? "";
      const id = b.id ?? "";
      const title = b.title ?? "";
      const fam = familyOf(tipo);
      if (!fam) {
        outBlocks.push({ type: tipo, id, title, error: `tipo de bloque no soportado: "${tipo}"` });
        continue;
      }
      const shard = shards.get(fam);
      const res = shard.renderTheme(JSON.stringify(b), theme);
      if (res.error) {
        outBlocks.push({ type: tipo, id, title, error: res.error });
      } else if (res.blocks && res.blocks[0]) {
        outBlocks.push(res.blocks[0]);
      }
    }
    return outBlocks;
  }

  return {
    manifest: man,
    loadedShards: () => Array.from(shards.keys()),
    types: () => Object.keys(man.types).filter((k) => !k.includes("/")).sort(),
    themes: () => core.themes(),
    parse: (text) => core.parse(text),
    expand: (text) => core.expand(text),
    expandFull,

    async validate(text) {
      const exp = await expandFull(text);
      if (exp.error) return exp;
      const blocks = [];
      for (const b of exp.blocks) {
        const fam = familyOf(b.type);
        if (!fam) {
          blocks.push({
            type: b.type ?? "",
            warnings: [{ level: "error", message: `no existe el tipo '${b.type ?? ""}'`, key: "type" }],
          });
          continue;
        }
        const shard = shards.get(fam);
        const res = shard.validate(JSON.stringify(b));
        blocks.push(res.blocks ? res.blocks[0] : { type: b.type, warnings: [{ level: "error", message: res.error }] });
      }
      const crossPayload = exp.defs
        ? JSON.stringify({ defs: exp.defs, blocks: exp.blocks })
        : JSON.stringify({ blocks: exp.blocks });
      const cross = core.validate(crossPayload);
      if (cross.crossWarnings && cross.crossWarnings.length > 0) {
        return { blocks, crossWarnings: cross.crossWarnings };
      }
      return { blocks };
    },

    async render(text, theme = null) {
      const exp = await expandFull(text);
      if (exp.error) return exp;
      return { blocks: renderExpandedBlocks(exp.blocks, theme) };
    },

    async renderMd(cuerpo, theme = null) {
      const exp = await expandFull(cuerpo);
      if (exp.error) return { name: "", types: [], titles: [], error: exp.error };
      const types = exp.blocks.map((b) => b.type ?? "");
      const titles = exp.blocks.map((b) => b.title ?? "");
      const outBlocks = renderExpandedBlocks(exp.blocks, theme);
      const svgs = [];
      for (const b of outBlocks) {
        if (b.error) return { name: exp.name, types, titles, error: b.error };
        svgs.push(b.svg);
      }
      const stacked = core.stack(svgs);
      if (stacked.error) return { name: exp.name, types, titles, error: stacked.error };
      return { name: exp.name, types, titles, svg: stacked.svg };
    },
  };
}
