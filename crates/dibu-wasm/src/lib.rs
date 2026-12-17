//! El motor de dibu para WebAssembly, con todas las familias de diagramas registradas.
//!
//! Tiene dos partes:
//!
//! - Una API pura ([`render`], [`render_md`], [`parse`], [`stack`], [`leer_tema`]) que recibe
//!   texto y devuelve JSON. La usan los puentes de cada entorno, como el plugin de Typst.
//! - Con la feature `abi-c` (por omisión), el puente C-ABI sin wasm-bindgen que usan dibu-web
//!   y dibu-myst: JS reserva memoria con `dibu_alloc`, copia el texto UTF-8, llama a una
//!   operación (que devuelve la longitud de la respuesta) y lee la respuesta JSON desde
//!   `dibu_out_ptr()`. La memoria de entrada se libera dentro de cada operación.
//!
//! Se compila con `cargo build --profile wasm -p dibu-wasm --target wasm32-unknown-unknown`;
//! el módulo resultante no tiene imports.

#![warn(clippy::missing_safety_doc)]

#[cfg(any(
    feature = "cs",
    feature = "comp",
    feature = "control",
    feature = "chem",
    feature = "math"
))]
use dibu_core::leer_bloques;
pub use dibu_core::Theme;
use dibu_core::{
    apilar_svgs_con_alineacion, expandir_documento, leer_documento_con_span, nombre_svg,
    nombre_svg_canonico, validar_conjunto, yaml_a_json_ordenado, Alineacion, ErrorDiagrama,
    OpcIntegridad, Registro,
};
use serde_json::{json, Value};
use std::sync::OnceLock;

/// Cuota máxima de entrada UTF-8 aceptada en WASM (2 MiB) para prevenir OOM/DoS en navegador.
pub const MAX_INPUT_BYTES: usize = 2 * 1024 * 1024;

fn verificar_cuota(texto: &str) -> Result<(), Value> {
    if texto.len() > MAX_INPUT_BYTES {
        return Err(json!({
            "error": format!(
                "entrada excede el límite de {} bytes (recibidos {})",
                MAX_INPUT_BYTES,
                texto.len()
            )
        }));
    }
    Ok(())
}

/// El registro con las familias de diagramas habilitadas en esta compilación.
pub fn registro() -> &'static Registro {
    static REG: OnceLock<Registro> = OnceLock::new();
    REG.get_or_init(|| {
        #[allow(unused_mut)]
        let mut reg = Registro::new();
        #[cfg(feature = "cs")]
        dibu_cs::registrar(&mut reg);
        #[cfg(feature = "control")]
        dibu_control::registrar(&mut reg);
        #[cfg(feature = "chem")]
        dibu_chem::registrar(&mut reg);
        #[cfg(feature = "comp")]
        dibu_comp::registrar(&mut reg);
        #[cfg(feature = "math")]
        dibu_math::registrar(&mut reg);
        reg
    })
}

/// Los tipos registrados: `["array", "bode", ...]`.
pub fn tipos() -> Value {
    json!(registro().tipos())
}

/// Los nombres de los themes predefinidos.
pub fn themes() -> Value {
    json!(dibu_core::PRESETS)
}

/// Un theme a partir de su descripción JSON: `null` (tinta), un nombre (`"dark"`) o
/// `{extends, colors, typography}`.
pub fn leer_tema(v: Option<&Value>) -> Result<Theme, String> {
    match v {
        None | Some(Value::Null) => Ok(Theme::para_tinta(true)),
        Some(t) => Theme::from_value(t, &Theme::para_tinta(true)).map_err(|e| e.to_string()),
    }
}

/// Lee un sobre JSON `{ "text": "…", "theme": … }`.
pub fn leer_sobre(crudo: &str) -> Result<(String, Theme), String> {
    let v: Value = serde_json::from_str(crudo).map_err(|e| format!("sobre JSON inválido: {e}"))?;
    let texto = v
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Ok((texto, leer_tema(v.get("theme"))?))
}

fn json_error(e: &ErrorDiagrama) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("error".into(), json!(e.to_string()));
    if let Some(u) = e.ubicacion() {
        obj.insert("line".into(), json!(u.linea));
        obj.insert("column".into(), json!(u.columna));
    }
    Value::Object(obj)
}

/// El primer bloque que no se dibuja por sí solo: su índice (0-based) y su tipo.
fn primer_bloque_fallido(
    reg: &Registro,
    bloques: &[dibu_core::Bloque],
    tema: &Theme,
) -> Option<(usize, String)> {
    bloques.iter().enumerate().find_map(|(i, b)| {
        reg.renderizar_con_tema(b, tema).err().map(|_| {
            let tipo = b.get("type").and_then(Value::as_str).unwrap_or("");
            (i, tipo.to_string())
        })
    })
}

/// Renderiza un texto YAML/JSON con uno o varios bloques, cada uno por separado.
/// Respuesta: `{"blocks":[{"type","id","title","svg"}|{"type","id","title","error","line"?,"column"?}]}` o `{"error","line"?,"column"?}`.
#[cfg(any(
    feature = "cs",
    feature = "comp",
    feature = "control",
    feature = "chem",
    feature = "math"
))]
pub fn render(texto: &str, tema: &Theme) -> Value {
    if let Err(e) = verificar_cuota(texto) {
        return e;
    }
    let reg = registro();
    let exp = match reg.expandir_texto(texto, None) {
        Ok(e) => e,
        Err(e) => return json_error(&e),
    };
    let salida: Vec<Value> = exp
        .bloques
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let b = &item.bloque;
            let tipo = b.get("type").and_then(Value::as_str).unwrap_or("");
            let id = b.get("id").and_then(Value::as_str).unwrap_or("");
            let titulo = b.get("title").and_then(Value::as_str).unwrap_or("");
            match reg.renderizar_con_tema(b, tema) {
                Ok(svg) => json!({ "type": tipo, "id": id, "title": titulo, "svg": svg }),
                Err(e) => {
                    let e = item.ubicar_error(e);
                    let mut obj = serde_json::Map::new();
                    obj.insert("type".into(), json!(tipo));
                    obj.insert("id".into(), json!(id));
                    obj.insert("title".into(), json!(titulo));
                    obj.insert("bloque".into(), json!(i + 1));
                    obj.insert("error".into(), json!(e.to_string()));
                    if let Some(u) = e.ubicacion() {
                        obj.insert("line".into(), json!(u.linea));
                        obj.insert("column".into(), json!(u.columna));
                    }
                    Value::Object(obj)
                }
            }
        })
        .collect();
    json!({ "blocks": salida })
}

#[cfg(not(any(
    feature = "cs",
    feature = "comp",
    feature = "control",
    feature = "chem",
    feature = "math"
)))]
pub fn render(_texto: &str, _tema: &Theme) -> Value {
    json!({ "error": "dibu_core no incluye familias gráficas; usá el shard de la familia" })
}

/// Renderiza el cuerpo de un fence ```estructura``` tal como lo hace `dibu sync-md`
/// (bloques apilados) y devuelve además el nombre de archivo `estructura-<hash>.svg`.
/// Respuesta: `{"name","types","titles","svg"}` o `{"name","types","titles","error","line"?,"column"?}`.
#[cfg(any(
    feature = "cs",
    feature = "comp",
    feature = "control",
    feature = "chem",
    feature = "math"
))]
pub fn render_md(cuerpo: &str, tema: &Theme) -> Value {
    if let Err(e) = verificar_cuota(cuerpo) {
        return json!({ "name": "", "types": [], "titles": [], "error": e["error"] });
    }
    let reg = registro();
    let (nombre, bloques) = match leer_documento_con_span(cuerpo) {
        Ok(doc) => {
            let usa_ctx = doc.usa_composicion();
            match expandir_documento(&doc, None, Some(reg)) {
                Ok(exp) => {
                    let planos: Vec<dibu_core::Bloque> =
                        exp.bloques.into_iter().map(|b| b.bloque).collect();
                    let nom = if usa_ctx {
                        nombre_svg_canonico(&planos)
                    } else {
                        nombre_svg(cuerpo)
                    };
                    (nom, planos)
                }
                Err(_) => (nombre_svg(cuerpo), leer_bloques(cuerpo).unwrap_or_default()),
            }
        }
        Err(_) => (nombre_svg(cuerpo), leer_bloques(cuerpo).unwrap_or_default()),
    };
    let campo = |k: &str| -> Vec<String> {
        bloques
            .iter()
            .map(|b| b.get(k).and_then(Value::as_str).unwrap_or("").to_string())
            .collect()
    };
    let (tipos, titulos) = (campo("type"), campo("title"));
    match reg.renderizar_bloque_markdown_con_tema(cuerpo, tema) {
        Ok(svg) => json!({ "name": nombre, "types": tipos, "titles": titulos, "svg": svg }),
        Err(e) => {
            let mut obj = serde_json::Map::new();
            obj.insert("name".into(), json!(nombre));
            obj.insert("types".into(), json!(tipos));
            obj.insert("titles".into(), json!(titulos));
            obj.insert("error".into(), json!(e.to_string()));
            if let Some(u) = e.ubicacion() {
                obj.insert("line".into(), json!(u.linea));
                obj.insert("column".into(), json!(u.columna));
            }
            // Qué bloque del cuerpo falla (1-based, de cuántos) y de qué tipo.
            obj.insert("bloques".into(), json!(bloques.len()));
            if let Some((i, tipo)) = primer_bloque_fallido(reg, &bloques, tema) {
                obj.insert("bloque".into(), json!(i + 1));
                obj.insert("tipo".into(), json!(tipo));
            }
            Value::Object(obj)
        }
    }
}

#[cfg(not(any(
    feature = "cs",
    feature = "comp",
    feature = "control",
    feature = "chem",
    feature = "math"
)))]
pub fn render_md(cuerpo: &str, _tema: &Theme) -> Value {
    json!({
        "name": nombre_svg(cuerpo),
        "types": [],
        "titles": [],
        "error": "dibu_core no incluye familias gráficas; usá el shard de la familia"
    })
}

/// Apila verticalmente una lista JSON de SVGs (`["<svg…>", …]`) o un objeto
/// `{"svgs": [...], "align"?: "left"|"center"|"right", "alignments"?: [...]}`.
/// Respuesta `{"svg"}` o `{"error"}`.
pub fn stack(lista_json: &str) -> Value {
    if let Err(e) = verificar_cuota(lista_json) {
        return e;
    }
    let val: Value = match serde_json::from_str(lista_json) {
        Ok(v) => v,
        Err(e) => return json!({ "error": format!("JSON inválido: {e}") }),
    };
    let (svgs, alineaciones, defecto) = match val {
        Value::Array(arr) => {
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                let Some(s) = item.as_str() else {
                    return json!({ "error": "cada elemento de la lista debe ser una cadena SVG" });
                };
                out.push(s.to_string());
            }
            (out, Vec::new(), Alineacion::Left)
        }
        Value::Object(obj) => {
            let Some(arr) = obj.get("svgs").and_then(Value::as_array) else {
                return json!({ "error": "el objeto para stack necesita la lista 'svgs'" });
            };
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                let Some(s) = item.as_str() else {
                    return json!({ "error": "cada elemento de 'svgs' debe ser una cadena SVG" });
                };
                out.push(s.to_string());
            }
            let def = match obj.get("align") {
                None | Some(Value::Null) => Alineacion::Left,
                Some(Value::String(s)) => match Alineacion::desde_str(s) {
                    Ok(a) => a,
                    Err(e) => return json!({ "error": e.to_string() }),
                },
                Some(_) => {
                    return json!({ "error": "'align' debe ser texto (left, center, right)" })
                }
            };
            let mut als = Vec::new();
            if let Some(a_arr) = obj.get("alignments").and_then(Value::as_array) {
                for item in a_arr {
                    match item {
                        Value::Null => als.push(def),
                        Value::String(s) => match Alineacion::desde_str(s) {
                            Ok(a) => als.push(a),
                            Err(e) => return json!({ "error": e.to_string() }),
                        },
                        _ => {
                            return json!({ "error": "cada elemento de 'alignments' debe ser left, center o right" })
                        }
                    }
                }
            }
            (out, als, def)
        }
        _ => return json!({ "error": "se espera una lista de SVGs o {svgs, align}" }),
    };
    match apilar_svgs_con_alineacion(&svgs, &alineaciones, defecto) {
        Ok(svg) => json!({ "svg": svg }),
        Err(e) => json!({ "error": e.to_string() }),
    }
}

/// Expande un documento YAML/JSON (`defaults`, `defs`, `$ref`, `extends`, `fromModel`)
/// a bloques planos autocontenidos. En `dibu_core.wasm` (sin familias compiladas) resuelve
/// `defaults`, `defs`, `$ref` y `extends` y conserva `defs` para que el shard resuelva `fromModel`.
/// Respuesta: `{"blocks":[...],"name":"estructura-<sha1>.svg","defs"?:{...}}` o `{"error","line"?,"column"?}`.
pub fn expand(texto: &str) -> Value {
    if let Err(e) = verificar_cuota(texto) {
        return e;
    }
    let reg = registro();
    let doc = match leer_documento_con_span(texto) {
        Ok(d) => d,
        Err(e) => return json_error(&e),
    };
    let usa_ctx = doc.usa_composicion();
    let reg_opt = if reg.tipos().is_empty() {
        None
    } else {
        Some(reg)
    };
    match expandir_documento(&doc, None, reg_opt) {
        Ok(exp) => {
            let planos: Vec<dibu_core::Bloque> =
                exp.bloques.into_iter().map(|b| b.bloque).collect();
            let nombre = if usa_ctx {
                nombre_svg_canonico(&planos)
            } else {
                nombre_svg(texto)
            };
            let bloques: Vec<Value> = planos.into_iter().map(Value::Object).collect();
            let mut resp = serde_json::Map::new();
            resp.insert("blocks".into(), Value::Array(bloques));
            resp.insert("name".into(), Value::String(nombre));
            if !exp.defs.is_empty() {
                resp.insert("defs".into(), Value::Object(exp.defs));
            }
            if let Some(al) = exp.align {
                resp.insert("align".into(), Value::String(al.as_str().to_string()));
            }
            Value::Object(resp)
        }
        Err(e) => json_error(&e),
    }
}

/// Valida uno o varios bloques YAML/JSON contra los esquemas registrados sin renderizarlos,
/// incluyendo integridad referencial cruzada cuando hay modelos en `defs`.
/// En `dibu_core` (sin familias), devuelve únicamente `crossWarnings` de integridad inter-diagrama.
/// Respuesta: `{"blocks":[{"type","warnings":[...]}],"crossWarnings"?:[...]}` o `{"error","line"?,"column"?}`.
pub fn validate(texto: &str) -> Value {
    if let Err(e) = verificar_cuota(texto) {
        return e;
    }
    let reg = registro();
    let doc = match leer_documento_con_span(texto) {
        Ok(d) => d,
        Err(e) => return json_error(&e),
    };
    let sin_familias = reg.tipos().is_empty();
    let reg_opt = if sin_familias { None } else { Some(reg) };
    let exp = match expandir_documento(&doc, None, reg_opt) {
        Ok(e) => e,
        Err(e) => return json_error(&e),
    };
    let salida: Vec<Value> = if sin_familias {
        Vec::new()
    } else {
        exp.bloques
            .iter()
            .map(|item| {
                let tipo = item
                    .bloque
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let avisos: Vec<Value> = reg
                    .validar_con_span(item)
                    .into_iter()
                    .map(|a| a.a_json())
                    .collect();
                json!({ "type": tipo, "warnings": avisos })
            })
            .collect()
    };
    let cruzados: Vec<Value> = validar_conjunto(&exp, OpcIntegridad::default())
        .into_iter()
        .map(|a| a.a_json())
        .collect();
    if cruzados.is_empty() {
        json!({ "blocks": salida })
    } else {
        json!({ "blocks": salida, "crossWarnings": cruzados })
    }
}

/// Parsea YAML/JSON y devuelve la raíz tal cual, `{"root": …}`, con el orden de claves
/// original (el editor visual lo necesita), o `{"error": …, "line"?: …, "column"?: …}`.
pub fn parse(texto: &str) -> String {
    if let Err(e) = verificar_cuota(texto) {
        return e.to_string();
    }
    match yaml_a_json_ordenado(texto) {
        Ok(raiz) => format!("{{\"root\":{raiz}}}"),
        Err(e) => json_error(&e).to_string(),
    }
}

#[cfg(feature = "abi-c")]
mod abi {
    //! El puente C-ABI: ver la documentación del crate.
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static SALIDA: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    fn guardar(bytes: Vec<u8>) -> usize {
        SALIDA.with(|s| {
            let mut s = s.borrow_mut();
            *s = bytes;
            s.len()
        })
    }

    fn responder(v: Value) -> usize {
        guardar(
            serde_json::to_vec(&v).unwrap_or_else(|_| b"{\"error\":\"serializacion\"}".to_vec()),
        )
    }

    /// Toma posesión del buffer reservado con `dibu_alloc` y lo convierte en String.
    unsafe fn tomar_texto(ptr: *mut u8, len: usize) -> Result<String, String> {
        if ptr.is_null() || len == 0 {
            return Ok(String::new());
        }
        let caja: Box<[u8]> = Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len));
        String::from_utf8(caja.into_vec()).map_err(|e| format!("UTF-8 inválido: {e}"))
    }

    /// Aplica `f` al texto de entrada, o responde el error de lectura.
    unsafe fn con_texto(ptr: *mut u8, len: usize, f: impl FnOnce(&str) -> Value) -> usize {
        match tomar_texto(ptr, len) {
            Ok(t) => responder(f(&t)),
            Err(e) => responder(json!({ "error": e })),
        }
    }

    #[no_mangle]
    pub extern "C" fn dibu_alloc(len: usize) -> *mut u8 {
        if len == 0 {
            return std::ptr::NonNull::<u8>::dangling().as_ptr();
        }
        Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
    }

    #[no_mangle]
    pub extern "C" fn dibu_out_ptr() -> *const u8 {
        SALIDA.with(|s| s.borrow().as_ptr())
    }

    #[no_mangle]
    pub extern "C" fn dibu_types() -> usize {
        responder(tipos())
    }

    #[cfg(feature = "coordinador")]
    #[no_mangle]
    pub extern "C" fn dibu_themes() -> usize {
        responder(themes())
    }

    /// # Safety
    /// `ptr` debe venir de `dibu_alloc(len)`.
    #[no_mangle]
    pub unsafe extern "C" fn dibu_render(ptr: *mut u8, len: usize, tinta: u32) -> usize {
        con_texto(ptr, len, |t| render(t, &Theme::para_tinta(tinta != 0)))
    }

    /// Como `dibu_render`, con un sobre JSON `{ "text", "theme" }`.
    ///
    /// # Safety
    /// `ptr` debe venir de `dibu_alloc(len)`.
    #[no_mangle]
    pub unsafe extern "C" fn dibu_render_theme(ptr: *mut u8, len: usize) -> usize {
        con_texto(ptr, len, |s| match leer_sobre(s) {
            Ok((t, tema)) => render(&t, &tema),
            Err(e) => json!({ "error": e }),
        })
    }

    /// # Safety
    /// `ptr` debe venir de `dibu_alloc(len)`.
    #[cfg(feature = "coordinador")]
    #[no_mangle]
    pub unsafe extern "C" fn dibu_render_md(ptr: *mut u8, len: usize, tinta: u32) -> usize {
        con_texto(ptr, len, |t| render_md(t, &Theme::para_tinta(tinta != 0)))
    }

    /// Como `dibu_render_md`, con un sobre JSON `{ "text", "theme" }`.
    ///
    /// # Safety
    /// `ptr` debe venir de `dibu_alloc(len)`.
    #[cfg(feature = "coordinador")]
    #[no_mangle]
    pub unsafe extern "C" fn dibu_render_md_theme(ptr: *mut u8, len: usize) -> usize {
        con_texto(ptr, len, |s| match leer_sobre(s) {
            Ok((t, tema)) => render_md(&t, &tema),
            Err(e) => json!({ "error": e }),
        })
    }

    /// # Safety
    /// `ptr` debe venir de `dibu_alloc(len)`.
    #[cfg(feature = "coordinador")]
    #[no_mangle]
    pub unsafe extern "C" fn dibu_stack(ptr: *mut u8, len: usize) -> usize {
        con_texto(ptr, len, stack)
    }

    /// # Safety
    /// `ptr` debe venir de `dibu_alloc(len)`.
    #[no_mangle]
    pub unsafe extern "C" fn dibu_expand(ptr: *mut u8, len: usize) -> usize {
        con_texto(ptr, len, expand)
    }

    /// # Safety
    /// `ptr` debe venir de `dibu_alloc(len)`.
    #[no_mangle]
    pub unsafe extern "C" fn dibu_validate(ptr: *mut u8, len: usize) -> usize {
        con_texto(ptr, len, validate)
    }

    /// # Safety
    /// `ptr` debe venir de `dibu_alloc(len)`.
    #[cfg(feature = "coordinador")]
    #[no_mangle]
    pub unsafe extern "C" fn dibu_parse(ptr: *mut u8, len: usize) -> usize {
        match tomar_texto(ptr, len) {
            Ok(t) => guardar(parse(&t).into_bytes()),
            Err(e) => responder(json!({ "error": e })),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_parse_stack_y_expand_sin_familias() {
        let (t, _) = leer_sobre(r#"{"text":"type: stack","theme":"dark"}"#).unwrap();
        assert_eq!(t, "type: stack");
        assert!(leer_sobre(r#"{"text":"","theme":"inexistente"}"#).is_err());
        assert_eq!(parse("b: 1\na: 2"), r#"{"root":{"b":1,"a":2}}"#);
        // `!blank` llega al editor como el sufijo `.blank`, que dibu lee igual.
        assert_eq!(
            parse("v: [1, !blank 40, !blank [2, ddf], x.blank]"),
            r#"{"root":{"v":[1,"40.blank",["2.blank","ddf.blank"],"x.blank"]}}"#
        );
        let exp =
            expand("defaults:\n  theme: dark\nblocks:\n  - type: array\n    values: [1, 2]\n");
        assert_eq!(exp["blocks"][0]["theme"], "dark");
        assert!(exp["name"].as_str().unwrap().starts_with("estructura-"));
    }

    #[cfg(all(
        feature = "cs",
        feature = "control",
        feature = "chem",
        feature = "comp",
        feature = "math"
    ))]
    #[test]
    fn render_y_errores() {
        let tema = Theme::para_tinta(true);
        let v = render("type: stack\nvalues: [1, 2]\n", &tema);
        assert!(v["blocks"][0]["svg"].as_str().unwrap().starts_with("<svg"));
        let v = render("type: no_existe\n", &tema);
        assert!(v["blocks"][0]["error"].is_string());
        assert_eq!(v["blocks"][0]["line"], 1);
        assert_eq!(v["blocks"][0]["column"], 1);
        let v = render("type: array\ntitle: Mal\nvalues: 123\n", &tema);
        assert!(v["blocks"][0]["error"]
            .as_str()
            .unwrap()
            .starts_with("3:1: "));
        assert_eq!(v["blocks"][0]["line"], 3);
        assert_eq!(v["blocks"][0]["column"], 1);
        let v = render("type: array\nvalues: [1, 2\n", &tema);
        assert!(v["error"].is_string());
        assert!(v["line"].as_u64().unwrap() >= 2);
        let v = render_md("type: stack\nvalues: [1]\n", &tema);
        assert!(v["name"].as_str().unwrap().starts_with("estructura-"));
        assert!(tipos().as_array().unwrap().len() >= 73);
        // El bloque que falla se identifica (1-based, y de cuántos), con su tipo.
        let cuerpo =
            "- type: array\n  values: [1]\n- type: no_existe\n- type: array\n  values: [2]\n";
        let v = render_md(cuerpo, &tema);
        assert!(v["error"].is_string());
        assert_eq!(v["bloque"], 2);
        assert_eq!(v["tipo"], "no_existe");
        assert_eq!(v["bloques"], 3);
        let v = render(cuerpo, &tema);
        assert_eq!(v["blocks"][1]["bloque"], 2);
    }

    #[cfg(all(
        feature = "cs",
        feature = "control",
        feature = "chem",
        feature = "comp",
        feature = "math"
    ))]
    #[test]
    fn validate_paridad_y_cobertura_total() {
        let reg = registro();
        for t in reg.tipos() {
            assert!(
                reg.esquema(t).is_some(),
                "el tipo '{t}' en dibu-wasm no tiene EsquemaTipo registrado"
            );
        }
        let yaml = "type: array\nvalus: [1]\nvalues: [1, 2]\n";
        let v = validate(yaml);
        let warnings = v["blocks"][0]["warnings"].as_array().unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0]["key"], "valus");
        assert_eq!(warnings[0]["line"], 2);
        assert_eq!(warnings[0]["column"], 1);

        // Paridad exacta con Registro::validar_con_span (mismo motor usado por CLI).
        let item = &dibu_core::leer_bloques_con_span(yaml).unwrap()[0];
        let cli_warnings: Vec<Value> = reg
            .validar_con_span(item)
            .into_iter()
            .map(|a| a.a_json())
            .collect();
        assert_eq!(warnings, &cli_warnings);

        // `expand` y validación cruzada en WASM.
        let doc = r##"
defs:
  sistema:
    plant: { num: [1], den: [1, 1] }
blocks:
  - type: bode
    fromModel: "#/defs/sistema"
"##;
        let exp = expand(doc);
        assert_eq!(exp["blocks"][0]["type"], "bode");
        assert_eq!(exp["blocks"][0]["systems"][0]["num"], json!([1]));
        let rendered = render(doc, &Theme::para_tinta(true));
        assert!(rendered["blocks"][0]["svg"]
            .as_str()
            .unwrap()
            .starts_with("<svg"));
    }

    #[test]
    fn cuota_anti_dos_rechaza_entradas_gigantes() {
        let gigante = "a".repeat(MAX_INPUT_BYTES + 1);
        assert!(render(&gigante, &Theme::para_tinta(true))["error"].is_string());
        assert!(expand(&gigante)["error"].is_string());
        assert!(validate(&gigante)["error"].is_string());
        assert!(stack(&gigante)["error"].is_string());
        assert!(parse(&gigante).contains("límite"));
    }

    #[test]
    fn themes_devuelve_presets_conocidos() {
        let ts = themes();
        let arr = ts.as_array().unwrap();
        assert!(arr.iter().any(|v| v == "ink"));
        assert!(arr.iter().any(|v| v == "dark"));
    }

    #[test]
    fn leer_tema_acepta_null_preset_y_override() {
        assert!(leer_tema(None).is_ok());
        assert!(leer_tema(Some(&Value::Null)).is_ok());
        assert!(leer_tema(Some(&json!("dark"))).is_ok());
        assert!(leer_tema(Some(
            &json!({"extends": "ink", "typography": {"scale": 1.2}})
        ))
        .is_ok());
        assert!(leer_tema(Some(&json!("inexistente"))).is_err());
    }

    #[test]
    fn leer_sobre_invalido_devuelve_error() {
        assert!(leer_sobre("no es json").is_err());
        let (txt, _) = leer_sobre(r#"{"text":"type: array","theme":null}"#).unwrap();
        assert_eq!(txt, "type: array");
    }

    #[test]
    fn stack_rechaza_json_invalido_y_svg_vacio() {
        assert!(stack("no json")["error"].is_string());
        assert!(stack("[]")["error"].is_string());
    }

    #[test]
    fn parse_devuelve_error_con_linea_en_yaml_roto() {
        let p: Value = serde_json::from_str(&parse("a: [1, 2\n")).unwrap();
        assert!(p["error"].is_string());
    }

    #[test]
    fn expand_reporta_ciclo_en_ref() {
        let e = expand("defs:\n  a: { $ref: '#/defs/b' }\n  b: { $ref: '#/defs/a' }\nblocks:\n  - type: array\n    values: { $ref: '#/defs/a' }\n");
        assert!(e["error"].as_str().unwrap().contains("ciclo"));
    }

    #[test]
    fn expand_calcula_nombre_canonico_con_defaults() {
        let e1 = expand("defaults:\n  theme: dark\nblocks:\n  - type: array\n    values: [1]\n");
        let e2 = expand("defaults:\n  theme: ink\nblocks:\n  - type: array\n    values: [1]\n");
        assert_ne!(e1["name"], e2["name"]);
    }

    #[test]
    fn validate_detecta_cross_warnings_en_defs_y_bloques() {
        let yaml = r#"
defs:
  planta:
    instruments:
      - { tag: PSHH-051, sil: 2 }
blocks:
  - type: cause_effect
    causes:
      - { id: PSHH-051, tag: PSHH-051, sil: 1 }
    effects:
      - { id: SDV-1 }
    matrix: []
"#;
        let v = validate(yaml);
        assert!(!v["crossWarnings"].as_array().unwrap().is_empty());
    }

    #[test]
    fn tipos_lista_coherente_con_registro() {
        let ts = tipos();
        assert_eq!(ts.as_array().unwrap().len(), registro().tipos().len());
    }
}
