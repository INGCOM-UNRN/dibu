//! Implementación modular de los subcomandos del CLI (`schema`, `expand`, `render`, `batch`, `sync-md`).

#[cfg(feature = "pdf")]
use crate::pdf;
use crate::{
    cargar_tema, cargar_y_expandir, extraer_cuerpos_markdown, id_archivo_seguro, sincronizar_dir,
    BatchReq, BatchResp, FormatoSalida,
};
use dibu_core::{
    nombre_svg_canonico, validar_conjunto, Bloque, ErrorDiagrama, OpcIntegridad, Registro, Theme,
};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub(crate) fn comando_schema(
    reg: &Registro,
    tipo: Option<String>,
    out_dir: Option<PathBuf>,
    introspect: bool,
) -> ExitCode {
    if introspect {
        let v = dibu_core::esquema::esquema_introspectivo(reg);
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
        let union = dibu_core::esquema::esquema_json_union(reg);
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
                let s = dibu_core::esquema::esquema_json_tipo_calificado(esq, cal.as_deref());
                println!("{}", serde_json::to_string_pretty(&s).unwrap_or_default());
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("Error: no existe el tipo '{t}'");
                ExitCode::from(2)
            }
        }
    } else {
        let union = dibu_core::esquema::esquema_json_union(reg);
        println!(
            "{}",
            serde_json::to_string_pretty(&union).unwrap_or_default()
        );
        ExitCode::SUCCESS
    }
}

pub(crate) fn comando_expand(reg: &Registro, archivo: &Path) -> ExitCode {
    match cargar_y_expandir(reg, archivo) {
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
    }
}

fn bloque_usa_blank(b: &Bloque) -> bool {
    b.iter()
        .any(|(k, v)| (k == "blank" || k.starts_with("blank")) && v.as_bool() == Some(true))
}

fn cargar_para_validate(
    reg: &Registro,
    archivo: &Path,
) -> Result<(dibu_core::DocumentoExpandido, bool), String> {
    if archivo == Path::new("-") {
        let mut buf = String::new();
        io::Read::read_to_string(&mut io::stdin(), &mut buf)
            .map_err(|e| format!("Error leyendo stdin: {e}"))?;
        let doc = dibu_core::leer_documento_con_span(&buf).map_err(|e| format!("stdin:{e}"))?;
        let usa_comp = doc.usa_composicion();
        let exp = dibu_core::expandir_documento(&doc, None, Some(reg))
            .map_err(|e| format!("stdin:{e}"))?;
        return Ok((exp, usa_comp));
    }
    if archivo
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
    {
        let contenido = fs::read_to_string(archivo)
            .map_err(|e| format!("{}: no se pudo leer: {e}", archivo.display()))?;
        let mut bloques = Vec::new();
        let mut defs_sesion: Bloque = serde_json::Map::new();
        let mut usa_comp = false;
        let mut origenes_modelo = BTreeMap::new();
        for cuerpo in extraer_cuerpos_markdown(&contenido) {
            let doc = dibu_core::leer_documento_con_span(&cuerpo)
                .map_err(|e| format!("{}:{e}", archivo.display()))?;
            if doc.usa_composicion() {
                usa_comp = true;
            }
            let ext = if defs_sesion.is_empty() {
                None
            } else {
                Some(&defs_sesion)
            };
            let exp = dibu_core::expandir_documento(&doc, ext, Some(reg))
                .map_err(|e| format!("{}:{e}", archivo.display()))?;
            defs_sesion = exp.defs;
            origenes_modelo.extend(exp.origenes_modelo);
            bloques.extend(exp.bloques);
        }
        return Ok((
            dibu_core::DocumentoExpandido {
                bloques,
                defs: defs_sesion,
                origenes_modelo,
            },
            usa_comp,
        ));
    }
    let contenido = fs::read_to_string(archivo)
        .map_err(|e| format!("{}: no se pudo leer: {e}", archivo.display()))?;
    let usa_comp = dibu_core::leer_documento_con_span(&contenido)
        .map(|d| d.usa_composicion())
        .unwrap_or(false);
    let exp = cargar_y_expandir(reg, archivo).map_err(|e| format!("{}:{e}", archivo.display()))?;
    Ok((exp, usa_comp))
}

pub(crate) fn comando_validate(
    reg: &Registro,
    archivos: &[PathBuf],
    como_json: bool,
    check_coverage: bool,
    report: bool,
) -> ExitCode {
    let mut total_avisos = 0usize;
    let mut bloques_json = Vec::new();
    let mut cruzados_json = Vec::new();
    let mut ids_globales: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut reportes_json = Vec::new();

    for archivo in archivos {
        let (exp, usa_comp) = match cargar_para_validate(reg, archivo) {
            Ok(v) => v,
            Err(e) => {
                if como_json {
                    println!(
                        "{}",
                        serde_json::json!({ "error": e, "blocks": [] })
                    );
                } else {
                    eprintln!("{e}");
                }
                return ExitCode::from(2);
            }
        };

        let mut n_blank = 0usize;
        let mut n_theme = 0usize;
        for item in &exp.bloques {
            let tipo = item
                .bloque
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if bloque_usa_blank(&item.bloque) {
                n_blank += 1;
            }
            if item.bloque.contains_key("theme") {
                n_theme += 1;
            }
            if let Some(id) = item
                .bloque
                .get("id")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                if let Some(prev) = ids_globales.insert(id.to_string(), archivo.clone()) {
                    if prev != *archivo {
                        let msg = format!(
                            "id duplicado '{id}' en {} (ya definido en {})",
                            archivo.display(),
                            prev.display()
                        );
                        total_avisos += 1;
                        if como_json {
                            cruzados_json.push(serde_json::json!({
                                "level": "warning",
                                "message": msg
                            }));
                        } else {
                            eprintln!("aviso: {msg}");
                        }
                    }
                }
            }
            let avisos = reg.validar_con_span(item);
            total_avisos += avisos.len();
            if como_json {
                let ws: Vec<serde_json::Value> = avisos.iter().map(|a| a.a_json()).collect();
                bloques_json.push(serde_json::json!({ "type": tipo, "warnings": ws }));
            } else {
                for a in &avisos {
                    eprintln!("{}:{a}", archivo.display());
                }
            }
        }
        let cruzados = validar_conjunto(&exp, OpcIntegridad { check_coverage });
        total_avisos += cruzados.len();
        if como_json {
            cruzados_json.extend(cruzados.iter().map(|a| a.a_json()));
        } else {
            for a in &cruzados {
                eprintln!("{}:{a}", archivo.display());
            }
        }
        if report {
            if como_json {
                reportes_json.push(serde_json::json!({
                    "file": archivo.display().to_string(),
                    "blocks": exp.bloques.len(),
                    "blank": n_blank,
                    "theme": n_theme,
                    "composition": usa_comp,
                }));
            } else {
                println!(
                    "{}: {} bloques ({} blank, {} theme, composición: {})",
                    archivo.display(),
                    exp.bloques.len(),
                    n_blank,
                    n_theme,
                    if usa_comp { "sí" } else { "no" }
                );
            }
        }
    }

    if como_json {
        let mut salida = serde_json::Map::new();
        salida.insert("blocks".into(), serde_json::Value::Array(bloques_json));
        if !cruzados_json.is_empty() {
            salida.insert(
                "crossWarnings".into(),
                serde_json::Value::Array(cruzados_json),
            );
        }
        if report {
            salida.insert("report".into(), serde_json::Value::Array(reportes_json));
        }
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::Value::Object(salida)).unwrap_or_default()
        );
    }
    if total_avisos == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn comando_render(
    reg: &Registro,
    archivo: PathBuf,
    output_dir: PathBuf,
    color: bool,
    theme: Option<String>,
    strict: bool,
    check_coverage: bool,
    format: FormatoSalida,
) -> ExitCode {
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
    let exp = match cargar_y_expandir(reg, &archivo) {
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
                    FormatoSalida::Svg => fs::write(&destino, svg).map_err(|e| e.to_string()),
                    #[cfg(feature = "pdf")]
                    FormatoSalida::Pdf => pdf::svg_a_pdf(&svg)
                        .and_then(|bytes| fs::write(&destino, bytes).map_err(|e| e.to_string())),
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

pub(crate) fn comando_batch(reg: &Registro, theme: Option<String>, strict: bool) -> ExitCode {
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
                            match tema_res.and_then(|t| reg.renderizar_con_tema(&req.block, &t)) {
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

pub(crate) fn comando_sync_md(
    reg: &Registro,
    rutas: Vec<PathBuf>,
    verificar: bool,
    color: bool,
    theme: Option<String>,
    only: Option<String>,
) -> ExitCode {
    let tema_base = match cargar_tema(theme.as_deref(), color) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Error: {e}");
            return ExitCode::from(2);
        }
    };
    let filtro: Option<BTreeSet<String>> = only.map(|s| {
        s.split(',')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_string)
            .collect()
    });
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
        let (c, e) = sincronizar_dir(reg, &d, &tema_base, !verificar, filtro.as_ref());
        cambios += c;
        errores += e;
    }
    if cambios > 0 && !verificar {
        eprintln!("Se actualizaron los SVG de los diagramas: agregalos al commit (git add).");
    }
    if cambios > 0 || errores > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Ejecuta una pasada incremental de `watch` usando `.dibu-cache.json` por hash canónico.
fn pasada_watch(
    reg: &Registro,
    archivo: &Path,
    output_dir: &Path,
    tema: &Theme,
) -> Result<(usize, usize), String> {
    let exp = cargar_y_expandir(reg, archivo).map_err(|e| format!("{}:{e}", archivo.display()))?;
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("no se pudo crear {}: {e}", output_dir.display()))?;
    let ruta_cache = output_dir.join(".dibu-cache.json");
    let mut cache: BTreeMap<String, String> = fs::read_to_string(&ruta_cache)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let mut nueva_cache: BTreeMap<String, String> = BTreeMap::new();
    let mut escritos = 0usize;
    let mut omitidos = 0usize;

    for (i, item) in exp.bloques.iter().enumerate() {
        let id_raw = item
            .bloque
            .get("id")
            .and_then(|v| v.as_str())
            .filter(|s| id_archivo_seguro(s));
        let nombre_arch = match id_raw {
            Some(id) => format!("{id}.svg"),
            None => format!("diagrama-{:03}.svg", i + 1),
        };
        let hash = nombre_svg_canonico(std::slice::from_ref(&item.bloque));
        let ruta_out = output_dir.join(&nombre_arch);
        if cache.get(&nombre_arch).map(String::as_str) == Some(hash.as_str()) && ruta_out.is_file()
        {
            omitidos += 1;
            nueva_cache.insert(nombre_arch, hash);
            continue;
        }
        let svg = reg
            .renderizar_con_tema(&item.bloque, tema)
            .map_err(|e| format!("{nombre_arch}: {e}"))?;
        fs::write(&ruta_out, svg)
            .map_err(|e| format!("no se pudo escribir {}: {e}", ruta_out.display()))?;
        println!("✓ Escrito: {}", ruta_out.display());
        escritos += 1;
        nueva_cache.insert(nombre_arch, hash);
    }

    cache = nueva_cache;
    if let Ok(json) = serde_json::to_string_pretty(&cache) {
        let _ = fs::write(&ruta_cache, json);
    }
    Ok((escritos, omitidos))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn comando_watch(
    reg: &Registro,
    archivo: PathBuf,
    output_dir: PathBuf,
    color: bool,
    theme: Option<String>,
    interval: u64,
    once: bool,
) -> ExitCode {
    let tema = match cargar_tema(theme.as_deref(), color) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Error: {e}");
            return ExitCode::from(2);
        }
    };
    let mut ultima_mtime = fs::metadata(&archivo).and_then(|m| m.modified()).ok();
    match pasada_watch(reg, &archivo, &output_dir, &tema) {
        Ok((e, o)) => {
            println!("watch: {e} escritos, {o} desde caché");
            if once {
                return ExitCode::SUCCESS;
            }
        }
        Err(e) => {
            eprintln!("Error: {e}");
            if once {
                return ExitCode::FAILURE;
            }
        }
    }
    let espera = std::time::Duration::from_millis(interval.max(100));
    loop {
        std::thread::sleep(espera);
        let mtime = fs::metadata(&archivo).and_then(|m| m.modified()).ok();
        if mtime != ultima_mtime {
            ultima_mtime = mtime;
            match pasada_watch(reg, &archivo, &output_dir, &tema) {
                Ok((e, o)) => println!("watch: {e} escritos, {o} desde caché"),
                Err(e) => eprintln!("Error: {e}"),
            }
        }
    }
}
