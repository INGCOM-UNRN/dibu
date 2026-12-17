#![warn(clippy::missing_safety_doc)]

use clap::{Parser, Subcommand};
use dibu_core::{
    alineacion_de_bloque, apilar_svgs_con_alineacion, expandir_documento, leer_documento_con_span,
    nombre_svg, nombre_svg_canonico, Alineacion, Bloque, DocumentoExpandido, ErrorDiagrama,
    Registro, Theme, PRESETS,
};
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod comandos;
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
    /// Valida uno o varios archivos YAML/JSON/Markdown (`-` para stdin) contra los esquemas e integridad cruzada.
    Validate {
        /// Uno o varios archivos YAML/JSON/Markdown (o `-` para leer desde stdin).
        #[arg(required = true)]
        archivos: Vec<PathBuf>,
        /// Emite el resultado en JSON (`{"blocks":[...],"crossWarnings":[...]}`).
        #[arg(long)]
        json: bool,
        /// Advierte sobre entidades de `defs` no cubiertas en ninguna vista.
        #[arg(long)]
        check_coverage: bool,
        /// Emite un reporte de cobertura (`blank`, `theme`, composición) y detecta IDs duplicados entre archivos.
        #[arg(long)]
        report: bool,
    },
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
        /// Actualiza selectivamente sólo los bloques cuyo `id` o nombre de SVG coincida (separados por coma).
        #[arg(long)]
        only: Option<String>,
    },
    /// Observa cambios en un archivo YAML/JSON y regenera sólo los SVGs modificados usando caché por hash canónico.
    Watch {
        archivo: PathBuf,
        #[arg(short, long, default_value = "output")]
        output_dir: PathBuf,
        #[arg(long)]
        color: bool,
        /// Preset de theme (ink, color, high-contrast, dark) o ruta a archivo YAML/JSON.
        #[arg(long)]
        theme: Option<String>,
        /// Intervalo de observación en milisegundos.
        #[arg(long, default_value_t = 500)]
        interval: u64,
        /// Ejecuta una única pasada incremental y termina (útil para CI y pruebas).
        #[arg(long)]
        once: bool,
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

fn extraer_cuerpos_markdown(texto: &str) -> Vec<(String, Option<Alineacion>)> {
    // Verificamos que la valla de cierre coincida con la de apertura.
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut cuerpos = Vec::new();
    let lineas: Vec<&str> = texto.lines().collect();
    let mut i = 0;
    // ```dibu [align=left|center|right] y los nombres heredados (```estructura, ```statics).
    let Ok(re_abre) = Regex::new(
        r"^(?P<valla>`{3,}|~{3,})[ \t]*(?:dibu|estructura|statics)(?:[ \t]+align[=:](?P<align>[A-Za-z]+))?[ \t]*$",
    ) else {
        return cuerpos;
    };
    while i < lineas.len() {
        if let Some(cap) = re_abre.captures(lineas[i]) {
            let valla = &cap["valla"];
            let align_valla = cap
                .name("align")
                .and_then(|m| Alineacion::desde_str(m.as_str()).ok());
            let mut cuerpo = Vec::new();
            i += 1;
            while i < lineas.len() && lineas[i].trim_end() != valla {
                cuerpo.push(lineas[i]);
                i += 1;
            }
            if i < lineas.len() {
                cuerpos.push((cuerpo.join("\n"), align_valla));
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

fn sincronizar_dir(
    reg: &Registro,
    dir: &Path,
    tema: &Theme,
    escribir: bool,
    filtro: Option<&BTreeSet<String>>,
) -> (usize, usize) {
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
    let mut pendientes: Vec<(String, Vec<Bloque>, PathBuf, Alineacion)> = Vec::new();
    for md in mds {
        let Ok(contenido) = fs::read_to_string(&md) else {
            eprintln!("Error: no se pudo leer {}", md.display());
            errores += 1;
            continue;
        };
        let mut defs_sesion: Bloque = serde_json::Map::new();
        for (cuerpo, align_valla) in extraer_cuerpos_markdown(&contenido) {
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
            let align_def = exp.align.or(align_valla).unwrap_or(Alineacion::Left);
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
                let pasa_filtro = match filtro {
                    None => true,
                    Some(ids) => {
                        ids.contains(&nombre)
                            || planos.iter().any(|b| {
                                b.get("id")
                                    .and_then(|v| v.as_str())
                                    .is_some_and(|id| ids.contains(id))
                            })
                    }
                };
                if pasa_filtro {
                    pendientes.push((nombre, planos, md.clone(), align_def));
                }
            }
        }
    }

    let resultados: Vec<_> = pendientes
        .par_iter()
        .map(|(nombre, bloques, md, align_def)| {
            let mut alineaciones = Vec::with_capacity(bloques.len());
            for b in bloques {
                match alineacion_de_bloque(b) {
                    Ok(a) => alineaciones.push(a.unwrap_or(*align_def)),
                    Err(e) => return (nombre, md, Err(e)),
                }
            }
            let res: Result<String, ErrorDiagrama> = bloques
                .iter()
                .map(|b| reg.renderizar_con_tema(b, tema))
                .collect::<Result<Vec<_>, _>>()
                .and_then(|svgs| apilar_svgs_con_alineacion(&svgs, &alineaciones, *align_def));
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

    if filtro.is_none() && destino.is_dir() {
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
        } => comandos::comando_schema(&reg, tipo, out_dir, introspect),
        Cmd::Expand { archivo } => comandos::comando_expand(&reg, &archivo),
        Cmd::Validate {
            archivos,
            json,
            check_coverage,
            report,
        } => comandos::comando_validate(&reg, &archivos, json, check_coverage, report),
        Cmd::Render {
            archivo,
            output_dir,
            color,
            theme,
            strict,
            check_coverage,
            format,
        } => comandos::comando_render(
            &reg,
            archivo,
            output_dir,
            color,
            theme,
            strict,
            check_coverage,
            format,
        ),
        Cmd::Batch { theme, strict } => comandos::comando_batch(&reg, theme, strict),
        Cmd::SyncMd {
            rutas,
            verificar,
            color,
            theme,
            only,
        } => comandos::comando_sync_md(&reg, rutas, verificar, color, theme, only),
        Cmd::Watch {
            archivo,
            output_dir,
            color,
            theme,
            interval,
            once,
        } => comandos::comando_watch(&reg, archivo, output_dir, color, theme, interval, once),
    }
}
