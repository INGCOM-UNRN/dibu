#![warn(clippy::missing_safety_doc)]

use clap::{Parser, Subcommand};
use dibu_core::{
    expandir_documento, leer_documento_con_span, nombre_svg, nombre_svg_canonico, validar_conjunto,
    Bloque, DocumentoExpandido, ErrorDiagrama, OpcIntegridad, Registro, Theme, PRESETS,
};
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(feature = "layout")]
mod layout;
#[cfg(feature = "pdf")]
mod pdf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum FormatoSalida {
    Svg,
    Pdf,
}

#[derive(Parser)]
#[command(
    name = "dibu",
    version,
    about = "Generador rápido de diagramas SVG educativos"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Lista los tipos de diagramas compilados en este binario.
    ListTypes {
        /// Muestra los identificadores calificados (`dominio/tipo`).
        #[arg(long)]
        qualified: bool,
        /// Muestra cada identificador calificado junto con su alias plano (`dominio/tipo\talias`).
        #[arg(long)]
        aliases: bool,
    },
    /// Lista los presets de theme disponibles.
    ListThemes,
    /// Exporta JSON Schema (Draft 2020-12) para los tipos registrados.
    Schema {
        /// Exporta sólo el esquema del tipo indicado.
        #[arg(long = "type")]
        tipo: Option<String>,
        /// Directorio donde escribir `<tipo>.schema.json` y `dibu.schema.json`.
        #[arg(long)]
        out_dir: Option<PathBuf>,
        /// Exporta el formato introspectivo compacto usado por `docs/manual/generar.py`.
        #[arg(long)]
        introspect: bool,
    },
    /// Expande un documento con `defaults`, `defs`, `$ref`, `extends`, `imports` o `fromModel`
    /// a bloques JSON planos autocontenidos.
    Expand { archivo: PathBuf },
    /// Renderiza un archivo YAML/JSON con uno o varios bloques a SVG.
    Render {
        archivo: PathBuf,
        #[arg(short, long, default_value = "output")]
        output_dir: PathBuf,
        #[arg(long)]
        color: bool,
        /// Preset de theme (ink, color, high-contrast, dark) o ruta a archivo YAML/JSON.
        #[arg(long)]
        theme: Option<String>,
        /// Valida los bloques contra sus esquemas y falla si hay avisos (campos desconocidos o valores fuera de rango).
        #[arg(long)]
        strict: bool,
        /// Con `--strict`, advierte sobre entidades del modelo maestro no cubiertas por ningún diagrama.
        #[arg(long)]
        check_coverage: bool,
        /// Formato de salida (`svg` por omisión, o `pdf` vectorial con feature `pdf`).
        #[arg(long, value_enum, default_value_t = FormatoSalida::Svg)]
        format: FormatoSalida,
    },
    /// Modo lote por stdin/stdout (JSONL): 1 spawn por examen/documento.
    Batch {
        /// Theme base opcional para la sesión (puede sobreescribirse por ítem en JSONL).
        #[arg(long)]
        theme: Option<String>,
        /// Valida cada bloque contra su esquema y rechaza bloques con avisos.
        #[arg(long)]
        strict: bool,
    },
    /// Sincroniza `<dir>/diagramas/estructura-<hash>.svg` a partir de archivos Markdown.
    SyncMd {
        #[arg(required = true)]
        rutas: Vec<PathBuf>,
        #[arg(long)]
        verificar: bool,
        #[arg(long)]
        color: bool,
        /// Preset de theme (ink, color, high-contrast, dark) o ruta a archivo YAML/JSON.
        #[arg(long)]
        theme: Option<String>,
    },
    /// Escribe en el archivo las posiciones (`at`) que elige la disposición automática para
    /// los equipos e instrumentos que no las tienen (`process`, `instrumentation`, `molecule`).
    /// Sin `--write`, sólo muestra qué cambiaría.
    #[cfg(feature = "layout")]
    Layout {
        /// Archivos `.yaml`, `.yml`, `.json` o `.md` (los bloques ```dibu), carpetas (se
        /// recorren), o `-` para leer de stdin y escribir el resultado en stdout.
        #[arg(required = true)]
        rutas: Vec<PathBuf>,
        /// Escribe los cambios en los archivos.
        #[arg(long, short)]
        write: bool,
        /// Recalcula también las posiciones que ya están escritas.
        #[arg(long)]
        reset: bool,
        /// Termina con código 1 si algún archivo tiene posiciones por escribir.
        #[arg(long)]
        check: bool,
    },
}

#[derive(Deserialize)]
struct BatchReq {
    id: String,
    block: Bloque,
    #[serde(default)]
    tinta: Option<bool>,
    #[serde(default)]
    theme: Option<serde_json::Value>,
    #[serde(default)]
    strict: bool,
}

fn cargar_tema(spec: Option<&str>, color: bool) -> Result<Theme, ErrorDiagrama> {
    let env_theme = std::env::var("DIBU_THEME").ok();
    let efectivo = spec.map(str::trim).filter(|s| !s.is_empty()).or_else(|| {
        env_theme
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    });
    match efectivo {
        Some(s) => {
            let ruta = Path::new(s);
            if ruta.is_file() {
                let contenido = fs::read_to_string(ruta)
                    .map_err(|e| ErrorDiagrama::new(format!("no se pudo leer theme {s}: {e}")))?;
                Theme::from_yaml_or_json_str(&contenido)
            } else {
                Theme::preset(s)
            }
        }
        None => Ok(Theme::para_tinta(!color)),
    }
}

fn id_archivo_seguro(id: &str) -> bool {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains('\0') {
        return false;
    }
    let mut comps = Path::new(id).components();
    matches!(
        (comps.next(), comps.next()),
        (Some(std::path::Component::Normal(_)), None)
    )
}

#[derive(Serialize)]
struct BatchResp {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    svg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<serde_json::Value>,
}

fn construir_registro() -> Registro {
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
    #[cfg(feature = "sheet")]
    dibu_sheet::registrar(&mut reg);
    reg
}

fn extraer_cuerpos_markdown(texto: &str) -> Vec<String> {
    // Verificamos que la valla de cierre coincida con la de apertura.
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut cuerpos = Vec::new();
    let lineas: Vec<&str> = texto.lines().collect();
    let mut i = 0;
    // ```dibu y los nombres heredados de statics y alucarD (```estructura, ```statics).
    let Ok(re_abre) =
        Regex::new(r"^(?P<valla>`{3,}|~{3,})[ \t]*(?:dibu|estructura|statics)[ \t]*$")
    else {
        return cuerpos;
    };
    while i < lineas.len() {
        if let Some(cap) = re_abre.captures(lineas[i]) {
            let valla = &cap["valla"];
            let mut cuerpo = Vec::new();
            i += 1;
            while i < lineas.len() && lineas[i].trim_end() != valla {
                cuerpo.push(lineas[i]);
                i += 1;
            }
            if i < lineas.len() {
                cuerpos.push(cuerpo.join("\n"));
            }
        }
        i += 1;
    }
    cuerpos
}

fn cargar_y_expandir(reg: &Registro, archivo: &Path) -> Result<DocumentoExpandido, ErrorDiagrama> {
    let texto = fs::read_to_string(archivo)
        .map_err(|e| ErrorDiagrama::new(format!("error leyendo {}: {e}", archivo.display())))?;
    let doc = leer_documento_con_span(&texto)?;
    let mut defs_ext = serde_json::Map::new();
    let dir_base = archivo.parent().unwrap_or_else(|| Path::new("."));
    for rel in &doc.imports {
        let ruta_imp = dir_base.join(rel);
        let contenido_imp = fs::read_to_string(&ruta_imp).map_err(|e| {
            ErrorDiagrama::new(format!(
                "imports: no se pudo leer {}: {e}",
                ruta_imp.display()
            ))
        })?;
        let doc_imp = leer_documento_con_span(&contenido_imp)?;
        for (k, v) in doc_imp.defs {
            defs_ext.insert(k, v);
        }
        for item in doc_imp.bloques {
            if item.bloque.get("type").and_then(|v| v.as_str()) == Some("defs") {
                for (k, v) in item.bloque {
                    if k != "type" && k != "id" {
                        defs_ext.insert(k, v);
                    }
                }
            }
        }
    }
    let ext_opt = if defs_ext.is_empty() {
        None
    } else {
        Some(&defs_ext)
    };
    expandir_documento(&doc, ext_opt, Some(reg))
}

fn sincronizar_dir(reg: &Registro, dir: &Path, tema: &Theme, escribir: bool) -> (usize, usize) {
    let destino = dir.join("diagramas");
    let mut esperados: BTreeMap<String, String> = BTreeMap::new();
    let mut errores = 0usize;
    let mut cambios = 0usize;

    let mut mds: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        })
        .collect();
    mds.sort();

    let mut vistos: BTreeSet<String> = BTreeSet::new();
    let mut pendientes: Vec<(String, Vec<Bloque>, PathBuf)> = Vec::new();
    for md in mds {
        let Ok(contenido) = fs::read_to_string(&md) else {
            eprintln!("Error: no se pudo leer {}", md.display());
            errores += 1;
            continue;
        };
        let mut defs_sesion: Bloque = serde_json::Map::new();
        for cuerpo in extraer_cuerpos_markdown(&contenido) {
            let doc = match leer_documento_con_span(&cuerpo) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("Error: {}: {e}", md.display());
                    errores += 1;
                    continue;
                }
            };
            let usa_ctx = doc.usa_composicion();
            let ext = if defs_sesion.is_empty() {
                None
            } else {
                Some(&defs_sesion)
            };
            let exp = match expandir_documento(&doc, ext, Some(reg)) {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("Error: {}: {e}", md.display());
                    errores += 1;
                    continue;
                }
            };
            defs_sesion = exp.defs;
            if exp.bloques.is_empty() {
                continue;
            }
            let planos: Vec<Bloque> = exp.bloques.into_iter().map(|b| b.bloque).collect();
            let nombre = if usa_ctx {
                nombre_svg_canonico(&planos)
            } else {
                nombre_svg(&cuerpo)
            };
            if vistos.insert(nombre.clone()) {
                pendientes.push((nombre, planos, md.clone()));
            }
        }
    }

    let resultados: Vec<_> = pendientes
        .par_iter()
        .map(|(nombre, bloques, md)| {
            let res: Result<String, ErrorDiagrama> = bloques
                .iter()
                .map(|b| reg.renderizar_con_tema(b, tema))
                .collect::<Result<Vec<_>, _>>()
                .and_then(|svgs| dibu_core::apilar_svgs(&svgs));
            (nombre, md, res)
        })
        .collect();

    for (nombre, md, res) in resultados {
        match res {
            Ok(svg) => {
                esperados.insert(nombre.clone(), svg);
            }
            Err(e) => {
                eprintln!("Error: {}: {e}", md.display());
                errores += 1;
            }
        }
    }

    for (nombre, svg) in &esperados {
        let ruta = destino.join(nombre);
        let igual = fs::read_to_string(&ruta).ok().as_deref() == Some(svg.as_str());
        if !igual {
            cambios += 1;
            if escribir {
                if let Err(e) = fs::create_dir_all(&destino).and_then(|_| fs::write(&ruta, svg)) {
                    eprintln!("Error: no se pudo escribir {}: {e}", ruta.display());
                    errores += 1;
                } else {
                    println!("✓ Escrito: {}", ruta.display());
                }
            } else {
                println!("Desactualizado: {}", ruta.display());
            }
        }
    }

    if destino.is_dir() {
        let mut existentes: Vec<PathBuf> = fs::read_dir(&destino)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("estructura-") && n.ends_with(".svg"))
            })
            .collect();
        existentes.sort();
        for ruta in existentes {
            let Some(nombre) = ruta.file_name().map(|n| n.to_string_lossy()) else {
                continue;
            };
            if !esperados.contains_key(nombre.as_ref()) {
                cambios += 1;
                if escribir {
                    if let Err(e) = fs::remove_file(&ruta) {
                        eprintln!("Error: no se pudo borrar {}: {e}", ruta.display());
                        errores += 1;
                    } else {
                        println!("✓ Borrado: {}", ruta.display());
                    }
                } else {
                    println!("Sobra: {}", ruta.display());
                }
            }
        }
        if escribir
            && fs::read_dir(&destino)
                .map(|mut it| it.next().is_none())
                .unwrap_or(false)
        {
            if let Err(e) = fs::remove_dir(&destino) {
                eprintln!(
                    "Error: no se pudo borrar directorio {}: {e}",
                    destino.display()
                );
                errores += 1;
            }
        }
    }

    (cambios, errores)
}

/// Los archivos de `rutas`: los dados y los `.yaml`, `.yml`, `.json` y `.md` de las carpetas.
#[cfg(feature = "layout")]
fn archivos_layout(rutas: &[PathBuf]) -> Vec<PathBuf> {
    fn recorrer(dir: &Path, salida: &mut Vec<PathBuf>) {
        let mut hijos: Vec<PathBuf> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        hijos.sort();
        for h in hijos {
            let oculto = h
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with('.'));
            if oculto {
                continue;
            }
            if h.is_dir() {
                recorrer(&h, salida);
            } else if h.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                ["yaml", "yml", "json", "md"].contains(&e.to_ascii_lowercase().as_str())
            }) {
                salida.push(h);
            }
        }
    }
    let mut salida = Vec::new();
    for r in rutas {
        if r.is_dir() {
            recorrer(r, &mut salida);
        } else {
            salida.push(r.clone());
        }
    }
    salida
}

#[cfg(feature = "layout")]
fn comando_layout(
    reg: &Registro,
    rutas: &[PathBuf],
    escribir: bool,
    todas: bool,
    verificar: bool,
) -> ExitCode {
    let es_md = |r: &Path| {
        r.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
    };
    let mostrar = |ruta: &str, cambios: &[layout::Cambio]| {
        for c in cambios {
            match &c.antes {
                Some(a) => eprintln!(
                    "{ruta}:{}: {} {} (antes {})",
                    c.linea,
                    c.id,
                    c.ahora,
                    a.split_whitespace().collect::<Vec<_>>().join(" ")
                ),
                None => eprintln!("{ruta}:{}: {} {}", c.linea, c.id, c.ahora),
            }
        }
    };
    if rutas.len() == 1 && rutas[0].as_os_str() == "-" {
        let mut texto = String::new();
        if let Err(e) = io::Read::read_to_string(&mut io::stdin(), &mut texto) {
            eprintln!("Error leyendo stdin: {e}");
            return ExitCode::from(2);
        }
        return match layout::disponer_yaml(reg, &texto, todas) {
            Ok((nuevo, cambios)) => {
                mostrar("-", &cambios);
                print!("{nuevo}");
                if verificar && !cambios.is_empty() {
                    ExitCode::from(1)
                } else {
                    ExitCode::SUCCESS
                }
            }
            Err(e) => {
                eprintln!("Error: {e}");
                ExitCode::from(2)
            }
        };
    }
    let mut errores = 0usize;
    let mut pendientes = 0usize;
    for ruta in archivos_layout(rutas) {
        let texto = match fs::read_to_string(&ruta) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Error leyendo {}: {e}", ruta.display());
                errores += 1;
                continue;
            }
        };
        let resultado = if es_md(&ruta) {
            layout::disponer_markdown(reg, &texto, todas)
        } else {
            layout::disponer_yaml(reg, &texto, todas)
        };
        let (nuevo, cambios) = match resultado {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Error: {}: {e}", ruta.display());
                errores += 1;
                continue;
            }
        };
        if cambios.is_empty() {
            continue;
        }
        mostrar(&ruta.display().to_string(), &cambios);
        if escribir {
            match fs::write(&ruta, nuevo) {
                Ok(()) => println!(
                    "✓ Escrito: {} ({} posiciones)",
                    ruta.display(),
                    cambios.len()
                ),
                Err(e) => {
                    eprintln!("Error escribiendo {}: {e}", ruta.display());
                    errores += 1;
                }
            }
        } else {
            pendientes += 1;
        }
    }
    if errores > 0 {
        ExitCode::from(2)
    } else if verificar && pendientes > 0 {
        ExitCode::from(1)
    } else {
        if !escribir && pendientes > 0 {
            eprintln!("({pendientes} archivo(s) con posiciones por escribir: --write las escribe)");
        }
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let reg = construir_registro();

    match cli.cmd {
        #[cfg(feature = "layout")]
        Cmd::Layout {
            rutas,
            write,
            reset,
            check,
        } => comando_layout(&reg, &rutas, write, reset, check),
        Cmd::ListTypes { qualified, aliases } => {
            if aliases {
                for (cal, alias) in reg.tipos_calificados() {
                    println!("{cal}\t{alias}");
                }
            } else if qualified {
                for (cal, _) in reg.tipos_calificados() {
                    println!("{cal}");
                }
            } else {
                for t in reg.tipos() {
                    println!("{t}");
                }
            }
            ExitCode::SUCCESS
        }
        Cmd::ListThemes => {
            for t in PRESETS {
                println!("{t}");
            }
            ExitCode::SUCCESS
        }
        Cmd::Schema {
            tipo,
            out_dir,
            introspect,
        } => {
            if introspect {
                let v = dibu_core::esquema::esquema_introspectivo(&reg);
                println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                return ExitCode::SUCCESS;
            }
            if let Some(dir) = out_dir {
                if let Err(e) = fs::create_dir_all(&dir) {
                    eprintln!("Error creando {}: {e}", dir.display());
                    return ExitCode::from(2);
                }
                for esq in reg.esquemas() {
                    let cal = reg.nombre_calificado(esq.tipo);
                    let s = dibu_core::esquema::esquema_json_tipo_calificado(esq, cal.as_deref());
                    let ruta = dir.join(format!("{}.schema.json", esq.tipo));
                    if let Err(e) = fs::write(
                        &ruta,
                        format!("{}\n", serde_json::to_string_pretty(&s).unwrap_or_default()),
                    ) {
                        eprintln!("Error escribiendo {}: {e}", ruta.display());
                        return ExitCode::from(2);
                    }
                }
                let union = dibu_core::esquema::esquema_json_union(&reg);
                let ruta_union = dir.join("dibu.schema.json");
                if let Err(e) = fs::write(
                    &ruta_union,
                    format!(
                        "{}\n",
                        serde_json::to_string_pretty(&union).unwrap_or_default()
                    ),
                ) {
                    eprintln!("Error escribiendo {}: {e}", ruta_union.display());
                    return ExitCode::from(2);
                }
                return ExitCode::SUCCESS;
            }
            if let Some(t) = tipo {
                match reg.esquema(&t) {
                    Some(esq) => {
                        let cal = reg.nombre_calificado(esq.tipo);
                        let s =
                            dibu_core::esquema::esquema_json_tipo_calificado(esq, cal.as_deref());
                        println!("{}", serde_json::to_string_pretty(&s).unwrap_or_default());
                        ExitCode::SUCCESS
                    }
                    None => {
                        eprintln!("Error: no existe el tipo '{t}'");
                        ExitCode::from(2)
                    }
                }
            } else {
                let union = dibu_core::esquema::esquema_json_union(&reg);
                println!(
                    "{}",
                    serde_json::to_string_pretty(&union).unwrap_or_default()
                );
                ExitCode::SUCCESS
            }
        }
        Cmd::Expand { archivo } => match cargar_y_expandir(&reg, &archivo) {
            Ok(exp) => {
                let bloques: Vec<serde_json::Value> = exp
                    .bloques
                    .into_iter()
                    .map(|b| serde_json::Value::Object(b.bloque))
                    .collect();
                let salida = serde_json::json!({ "blocks": bloques });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&salida).unwrap_or_default()
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{}:{e}", archivo.display());
                ExitCode::from(2)
            }
        },
        Cmd::Render {
            archivo,
            output_dir,
            color,
            theme,
            strict,
            check_coverage,
            format,
        } => {
            #[cfg(not(feature = "pdf"))]
            if format == FormatoSalida::Pdf {
                eprintln!(
                    "Error: esta compilación de dibu no incluye soporte PDF (compilar con --features pdf)"
                );
                return ExitCode::from(2);
            }
            let tema_base = match cargar_tema(theme.as_deref(), color) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error: {e}");
                    return ExitCode::from(2);
                }
            };
            let exp = match cargar_y_expandir(&reg, &archivo) {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("{}:{e}", archivo.display());
                    return ExitCode::from(2);
                }
            };
            let mut fallo_estricto = false;
            if strict {
                let cruzados = validar_conjunto(&exp, OpcIntegridad { check_coverage });
                if !cruzados.is_empty() {
                    for a in &cruzados {
                        eprintln!("{}:{a}", archivo.display());
                    }
                    fallo_estricto = true;
                }
            }
            let bloques = exp.bloques;
            if let Err(e) = fs::create_dir_all(&output_dir) {
                eprintln!("Error creando {}: {e}", output_dir.display());
                return ExitCode::from(2);
            }
            let stem = archivo
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("bloque");
            enum ResultadoBloque {
                Saltado(usize, String),
                ErrorEstricto(Vec<dibu_core::Aviso>),
                ErrorSeguridad(usize, ErrorDiagrama),
                Renderizado(PathBuf, Result<String, ErrorDiagrama>, usize),
            }

            let resultados: Vec<ResultadoBloque> = bloques
                .par_iter()
                .enumerate()
                .map(|(idx, item)| {
                    let n = idx + 1;
                    let bloque = &item.bloque;
                    if strict {
                        let avisos = reg.validar_con_span(item);
                        if !avisos.is_empty() {
                            return ResultadoBloque::ErrorEstricto(avisos);
                        }
                    }
                    let tipo = bloque.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    if !reg.contiene(tipo) {
                        return ResultadoBloque::Saltado(n, tipo.to_string());
                    }
                    let id = match bloque
                        .get("id")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                    {
                        Some(raw_id) => {
                            if !id_archivo_seguro(raw_id) {
                                let e = item.ubicar_error(ErrorDiagrama::new(format!(
                                    "id inválido {raw_id:?} (no puede contener rutas ni '..')"
                                )));
                                return ResultadoBloque::ErrorSeguridad(n, e);
                            }
                            raw_id.to_string()
                        }
                        None => format!("{stem}_{n}"),
                    };
                    let ext = match format {
                        FormatoSalida::Svg => "svg",
                        FormatoSalida::Pdf => "pdf",
                    };
                    let destino = output_dir.join(format!("{id}.{ext}"));
                    let res = reg
                        .renderizar_con_tema(bloque, &tema_base)
                        .map_err(|e| item.ubicar_error(e));
                    ResultadoBloque::Renderizado(destino, res, n)
                })
                .collect();

            let mut escritos = 0usize;
            let mut errores = 0usize;
            let mut error_seguridad = false;
            for r in resultados {
                match r {
                    ResultadoBloque::Saltado(n, tipo) => {
                        eprintln!("Aviso: bloque {n} ({tipo:?}) no soportado; se saltea.");
                    }
                    ResultadoBloque::ErrorEstricto(avisos) => {
                        for a in &avisos {
                            eprintln!("{}:{a}", archivo.display());
                        }
                        fallo_estricto = true;
                    }
                    ResultadoBloque::ErrorSeguridad(n, e) => {
                        eprintln!("Error: {}:{e} (bloque {n})", archivo.display());
                        error_seguridad = true;
                    }
                    ResultadoBloque::Renderizado(destino, Ok(svg), _) => {
                        let res_escritura: Result<(), String> = match format {
                            FormatoSalida::Svg => {
                                fs::write(&destino, svg).map_err(|e| e.to_string())
                            }
                            #[cfg(feature = "pdf")]
                            FormatoSalida::Pdf => pdf::svg_a_pdf(&svg).and_then(|bytes| {
                                fs::write(&destino, bytes).map_err(|e| e.to_string())
                            }),
                            #[cfg(not(feature = "pdf"))]
                            FormatoSalida::Pdf => unreachable!(),
                        };
                        if let Err(e) = res_escritura {
                            eprintln!("Error escribiendo {}: {e}", destino.display());
                            errores += 1;
                            continue;
                        }
                        println!("✓ {}", destino.display());
                        escritos += 1;
                    }
                    ResultadoBloque::Renderizado(_, Err(e), n) => {
                        eprintln!("Error: {}:{e} (bloque {n})", archivo.display());
                        errores += 1;
                    }
                }
            }
            if escritos > 0 && errores == 0 && !error_seguridad && !fallo_estricto {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Cmd::Batch { theme, strict } => {
            let tema_sesion = match cargar_tema(theme.as_deref(), false) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error: {e}");
                    return ExitCode::from(2);
                }
            };
            let stdin = io::stdin();
            let mut reader = io::BufReader::new(stdin.lock());
            let stdout = io::stdout();
            let mut out = io::BufWriter::new(stdout.lock());
            let procesar_linea = |raw: &[u8]| -> Option<BatchResp> {
                match std::str::from_utf8(raw) {
                    Ok(linea) => {
                        let trimmed = linea.trim();
                        if trimmed.is_empty() {
                            return None;
                        }
                        Some(match serde_json::from_str::<BatchReq>(trimmed) {
                            Ok(req) => {
                                let tema_res = if let Some(ref tv) = req.theme {
                                    let base = match req.tinta {
                                        Some(t) => Theme::para_tinta(t),
                                        None => tema_sesion.clone(),
                                    };
                                    Theme::from_value(tv, &base)
                                } else if let Some(t) = req.tinta {
                                    if theme.is_some() && t {
                                        Ok(tema_sesion.clone())
                                    } else {
                                        Ok(Theme::para_tinta(t))
                                    }
                                } else {
                                    Ok(tema_sesion.clone())
                                };
                                let avisos: Vec<serde_json::Value> = if strict || req.strict {
                                    reg.validar(&req.block)
                                        .into_iter()
                                        .map(|a| a.a_json())
                                        .collect()
                                } else {
                                    Vec::new()
                                };
                                if !avisos.is_empty() {
                                    BatchResp {
                                        id: req.id,
                                        svg: None,
                                        error: Some("validación estricta fallida".into()),
                                        warnings: avisos,
                                    }
                                } else {
                                    match tema_res
                                        .and_then(|t| reg.renderizar_con_tema(&req.block, &t))
                                    {
                                        Ok(svg) => BatchResp {
                                            id: req.id,
                                            svg: Some(svg),
                                            error: None,
                                            warnings: Vec::new(),
                                        },
                                        Err(e) => BatchResp {
                                            id: req.id,
                                            svg: None,
                                            error: Some(e.to_string()),
                                            warnings: Vec::new(),
                                        },
                                    }
                                }
                            }
                            Err(e) => BatchResp {
                                id: String::new(),
                                svg: None,
                                error: Some(format!("JSON inválido: {e}")),
                                warnings: Vec::new(),
                            },
                        })
                    }
                    Err(e) => Some(BatchResp {
                        id: String::new(),
                        svg: None,
                        error: Some(format!("UTF-8 inválido: {e}")),
                        warnings: Vec::new(),
                    }),
                }
            };
            let mut rafaga: Vec<Vec<u8>> = Vec::with_capacity(64);
            loop {
                rafaga.clear();
                let mut buf = Vec::new();
                match reader.read_until(b'\n', &mut buf) {
                    Ok(0) => break,
                    Ok(_) => rafaga.push(buf),
                    Err(e) => {
                        eprintln!("Error leyendo stdin: {e}");
                        break;
                    }
                }
                // Drena líneas ya disponibles en el buffer sin bloquear clientes interactivos.
                while rafaga.len() < 64 && !reader.buffer().is_empty() {
                    let mut extra = Vec::new();
                    match reader.read_until(b'\n', &mut extra) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => rafaga.push(extra),
                    }
                }
                let resps: Vec<Option<BatchResp>> = if rafaga.len() > 1 {
                    rafaga.par_iter().map(|b| procesar_linea(b)).collect()
                } else {
                    rafaga.iter().map(|b| procesar_linea(b)).collect()
                };
                let mut roto = false;
                for resp in resps.into_iter().flatten() {
                    let Ok(linea_json) = serde_json::to_string(&resp) else {
                        continue;
                    };
                    if writeln!(out, "{linea_json}").is_err() {
                        roto = true;
                        break;
                    }
                }
                if roto {
                    break;
                }
                let _ = out.flush();
            }
            let _ = out.flush();
            ExitCode::SUCCESS
        }
        Cmd::SyncMd {
            rutas,
            verificar,
            color,
            theme,
        } => {
            let tema_base = match cargar_tema(theme.as_deref(), color) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Error: {e}");
                    return ExitCode::from(2);
                }
            };
            let mut dirs: BTreeSet<PathBuf> = BTreeSet::new();
            let mut errores = 0usize;
            for r in rutas {
                if !r.exists() {
                    eprintln!("Error: ruta no encontrada: {}", r.display());
                    errores += 1;
                    continue;
                }
                if r.is_dir() {
                    match r.canonicalize() {
                        Ok(c) => {
                            dirs.insert(c);
                        }
                        Err(e) => {
                            eprintln!("Error: no se pudo resolver {}: {e}", r.display());
                            errores += 1;
                        }
                    }
                } else if r
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                {
                    let parent = match r.parent() {
                        Some(p) if !p.as_os_str().is_empty() => p,
                        _ => Path::new("."),
                    };
                    match parent.canonicalize() {
                        Ok(p) => {
                            dirs.insert(p);
                        }
                        Err(e) => {
                            eprintln!("Error: no se pudo resolver {}: {e}", r.display());
                            errores += 1;
                        }
                    }
                } else {
                    eprintln!(
                        "Aviso: {} no es un directorio ni un archivo .md; se ignora.",
                        r.display()
                    );
                }
            }
            let mut cambios = 0usize;
            for d in dirs {
                let (c, e) = sincronizar_dir(&reg, &d, &tema_base, !verificar);
                cambios += c;
                errores += e;
            }
            if cambios > 0 && !verificar {
                eprintln!(
                    "Se actualizaron los SVG de los diagramas: agregalos al commit (git add)."
                );
            }
            if cambios > 0 || errores > 0 {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
    }
}
