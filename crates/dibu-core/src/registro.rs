//! Registro de tipos de diagrama, despacho de render/disposición/proyectores y apilado SVG.

use crate::blancos::{
    contiene_sufijo_blanco, normalizar_blancos, plano, recolectar_numeros_en_blanco, ruta_legible,
    rutas_en_blanco, sin_marcas,
};
use crate::composicion::{expandir_documento, DocumentoExpandido, ProyectorFn};
use crate::esquema::{self, Aviso, EsquemaTipo};
use crate::lienzo::{esc, fmt_num_clean, sha1_hex, ContextoRender, Lienzo};
use crate::yaml::{leer_bloques_con_span, leer_documento_con_span, BloqueConSpan};
use crate::{
    pide_pagina, Bloque, ComponerPaginaFn, DiagnosticoFn, ErrorDiagrama, MedirPaginaFn, RenderFn,
    Theme, MAX_SVG_DIM, MAX_SVG_DIM_I64,
};
#[cfg(feature = "disposicion")]
use crate::{DisponerFn, DisposicionResultado, RutasAutoFn};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Parsea YAML o JSON en una lista de bloques (admite bloque único, lista o `{blocks: [...]}`).
pub fn leer_bloques(texto: &str) -> Result<Vec<Bloque>, ErrorDiagrama> {
    Ok(leer_bloques_con_span(texto)?
        .into_iter()
        .map(|b| b.bloque)
        .collect())
}

#[cfg(feature = "disposicion")]
type EntradaDisposicion = (DisponerFn, Option<(RutasAutoFn, &'static str)>);

/// Registro de renderizadores por nombre de `type`.
#[derive(Default)]
pub struct Registro {
    mapa: BTreeMap<&'static str, RenderFn>,
    dominios: BTreeMap<&'static str, &'static str>,
    calificados: BTreeMap<String, &'static str>,
    dominio_actual: Option<&'static str>,
    pagina: Option<(MedirPaginaFn, ComponerPaginaFn)>,
    #[cfg(feature = "disposicion")]
    disposiciones: BTreeMap<&'static str, EntradaDisposicion>,
    esquemas: BTreeMap<&'static str, EsquemaTipo>,
    proyectores: BTreeMap<&'static str, ProyectorFn>,
    diagnosticos: BTreeMap<&'static str, DiagnosticoFn>,
}

impl Registro {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ejecuta `f` asociando al dominio `dominio` todos los tipos registrados dentro del bloque.
    /// Cada tipo queda accesible tanto por su identificador calificado (`dominio/tipo`) como por
    /// su alias plano retrocompatible (`tipo`).
    pub fn en_dominio(&mut self, dominio: &'static str, f: impl FnOnce(&mut Self)) {
        let anterior = self.dominio_actual.replace(dominio);
        f(self);
        self.dominio_actual = anterior;
    }

    pub fn registrar(&mut self, tipo: &'static str, f: RenderFn) {
        self.mapa.insert(tipo, f);
        if let Some(dom) = self.dominio_actual {
            self.dominios.insert(tipo, dom);
            self.calificados.insert(format!("{dom}/{tipo}"), tipo);
        }
    }

    /// Registra una función de diagnósticos no fatales (avisos) para un tipo de diagrama.
    pub fn registrar_diagnostico(&mut self, tipo: &'static str, f: DiagnosticoFn) {
        self.diagnosticos.insert(tipo, f);
    }

    /// Ejecuta los diagnósticos registrados para `tipo` (alias plano o `dominio/tipo`).
    pub fn diagnosticar(&self, tipo: &str, bloque: &Bloque) -> Vec<Aviso> {
        let Some(alias) = self.resolver_tipo(tipo) else {
            return Vec::new();
        };
        self.diagnosticos
            .get(alias)
            .map_or_else(Vec::new, |f| f(bloque))
    }

    /// Renderiza un bloque y devuelve también los avisos no fatales detectados.
    pub fn renderizar_con_avisos(
        &self,
        bloque: &Bloque,
        tinta: bool,
    ) -> Result<(String, Vec<Aviso>), ErrorDiagrama> {
        let svg = self.renderizar(bloque, tinta)?;
        let avisos = bloque
            .get("type")
            .and_then(Value::as_str)
            .map_or_else(Vec::new, |t| self.diagnosticar(t, bloque));
        Ok((svg, avisos))
    }

    /// Resuelve un identificador de tipo (alias plano como `"array"` o calificado como
    /// `"cs/array"`) a la clave registrada en el mapa interno.
    pub fn resolver_tipo(&self, tipo: &str) -> Option<&'static str> {
        if let Some((&k, _)) = self.mapa.get_key_value(tipo) {
            return Some(k);
        }
        self.calificados.get(tipo).copied()
    }

    /// Devuelve el identificador calificado `dominio/tipo` de un tipo registrado, si pertenece a un dominio.
    pub fn nombre_calificado(&self, tipo: &str) -> Option<String> {
        let alias = self.resolver_tipo(tipo)?;
        let dom = self.dominios.get(alias)?;
        Some(format!("{dom}/{alias}"))
    }

    /// Pares `(calificado, alias)` ordenados alfabéticamente para todos los tipos registrados.
    pub fn tipos_calificados(&self) -> Vec<(String, &'static str)> {
        self.mapa
            .keys()
            .map(|&alias| {
                let cal = match self.dominios.get(alias) {
                    Some(&dom) => format!("{dom}/{alias}"),
                    None => alias.to_string(),
                };
                (cal, alias)
            })
            .collect()
    }

    /// Registra un motor de disposición automática (`dibu layout`) para un tipo.
    #[cfg(feature = "disposicion")]
    pub fn registrar_disposicion(
        &mut self,
        tipo: &'static str,
        disponer: DisponerFn,
        rutas: Option<(RutasAutoFn, &'static str)>,
    ) {
        self.disposiciones.insert(tipo, (disponer, rutas));
    }

    /// Calcula las posiciones automáticas de un bloque si su `type` tiene disposición registrada.
    #[cfg(feature = "disposicion")]
    pub fn disponer(
        &self,
        bloque: &Bloque,
        todas: bool,
    ) -> Result<Option<DisposicionResultado>, ErrorDiagrama> {
        let Some(tipo_raw) = bloque.get("type").and_then(Value::as_str) else {
            return Ok(None);
        };
        let Some(tipo) = self.resolver_tipo(tipo_raw) else {
            return Ok(None);
        };
        let Some(&(disponer, rutas)) = self.disposiciones.get(tipo) else {
            return Ok(None);
        };
        let posiciones = disponer(bloque, todas)?;
        let (lineas, ruta) = match rutas {
            Some((f, r)) => (f(bloque, todas)?, r),
            None => (Vec::new(), ""),
        };
        Ok(Some((posiciones, lineas, ruta)))
    }

    /// Habilita el modo de página completa (`page`).
    pub fn registrar_pagina(&mut self, medir: MedirPaginaFn, componer: ComponerPaginaFn) {
        self.pagina = Some((medir, componer));
    }

    /// ¿Esta compilación tiene el modo de página completa?
    pub fn tiene_pagina(&self) -> bool {
        self.pagina.is_some()
    }

    pub fn tipos(&self) -> Vec<&'static str> {
        self.mapa.keys().copied().collect()
    }

    pub fn contiene(&self, tipo: &str) -> bool {
        self.resolver_tipo(tipo).is_some()
    }

    /// Registra el descriptor de esquema para un tipo de diagrama.
    pub fn registrar_esquema(&mut self, esquema: EsquemaTipo) {
        self.esquemas.insert(esquema.tipo, esquema);
    }

    /// Registra una lista estática de descriptores de esquema.
    pub fn registrar_esquemas(&mut self, esquemas: &[EsquemaTipo]) {
        for &e in esquemas {
            self.registrar_esquema(e);
        }
    }

    pub fn esquema(&self, tipo: &str) -> Option<&EsquemaTipo> {
        let alias = self.resolver_tipo(tipo)?;
        self.esquemas.get(alias)
    }

    pub fn esquemas(&self) -> impl Iterator<Item = &EsquemaTipo> {
        self.esquemas.values()
    }

    /// Registra un proyector (`fromModel`) para el tipo `tipo`.
    pub fn registrar_proyector(&mut self, tipo: &'static str, f: ProyectorFn) {
        self.proyectores.insert(tipo, f);
    }

    /// Ejecuta el proyector registrado para `tipo` sobre `modelo` y `params`.
    pub fn proyectar(
        &self,
        tipo: &str,
        modelo: &Value,
        params: &Bloque,
        bloque: &Bloque,
    ) -> Result<Bloque, ErrorDiagrama> {
        let canon = self
            .resolver_tipo(tipo)
            .ok_or_else(|| ErrorDiagrama::new(format!("tipo de bloque no soportado: {tipo:?}")))?;
        let f = self.proyectores.get(canon).ok_or_else(|| {
            ErrorDiagrama::new(format!(
                "el tipo '{canon}' no tiene un proyector fromModel registrado"
            ))
        })?;
        f(modelo, params, bloque)
    }

    /// Parsea y expande un texto YAML/JSON (resolviendo `defaults`, `defs`, `$ref`, `extends`,
    /// `type: defs` y `fromModel`) con definiciones externas opcionales.
    pub fn expandir_texto(
        &self,
        texto: &str,
        defs_externos: Option<&Bloque>,
    ) -> Result<DocumentoExpandido, ErrorDiagrama> {
        let doc = leer_documento_con_span(texto)?;
        expandir_documento(&doc, defs_externos, Some(self))
    }

    /// Valida un bloque contra su esquema registrado y devuelve errores/avisos.
    pub fn validar(&self, bloque: &Bloque) -> Vec<Aviso> {
        esquema::validar_bloque(self, bloque)
    }

    /// Valida un bloque con spans, adjuntando `línea:columna` a cada aviso.
    pub fn validar_con_span(&self, item: &BloqueConSpan) -> Vec<Aviso> {
        esquema::validar_bloque_con_span(self, item)
    }

    pub fn renderizar(&self, bloque: &Bloque, tinta: bool) -> Result<String, ErrorDiagrama> {
        self.renderizar_con_tema(bloque, &Theme::para_tinta(tinta))
    }

    pub fn renderizar_con_tema(
        &self,
        bloque: &Bloque,
        tema_base: &Theme,
    ) -> Result<String, ErrorDiagrama> {
        // Un bloque que no pasó por `leer_bloques` (JSON de la API) también admite `X.blank`.
        let normalizado;
        let bloque = if bloque.values().any(contiene_sufijo_blanco) {
            normalizado = match normalizar_blancos(Value::Object(bloque.clone())) {
                Value::Object(m) => m,
                _ => unreachable!("normalizar un objeto da un objeto"),
            };
            &normalizado
        } else {
            bloque
        };
        let raiz = Value::Object(bloque.clone());
        let mut blancos = Vec::new();
        rutas_en_blanco(&raiz, "", &mut blancos);
        if blancos.is_empty() {
            return self
                .renderizar_interno(bloque, tema_base, None)
                .map(|(svg, _)| svg);
        }
        // Con valores en blanco, cada uno tiene que cambiar el dibujo: si sin su marca sale igual,
        // el diagrama no lo dibuja en blanco (lo calcula y lo muestra con otro formato, o no lo
        // muestra), y se avisa en lugar de dejar la respuesta a la vista.
        let sin_marca = |ruta: &str| -> Bloque {
            let mut v = raiz.clone();
            if let Some(x) = v.pointer_mut(ruta) {
                *x = plano(x).into_owned();
            }
            match v {
                Value::Object(m) => m,
                _ => unreachable!(),
            }
        };
        let (svg, sufijo) = match self.renderizar_interno(bloque, tema_base, None) {
            Ok(r) => r,
            Err(e) => {
                for ruta in &blancos {
                    if self
                        .renderizar_interno(&sin_marca(ruta), tema_base, None)
                        .is_ok()
                    {
                        return Err(ErrorDiagrama::new(format!(
                            "{}: este diagrama no admite un valor en blanco ahí ({})",
                            ruta_legible(ruta),
                            sin_marcas(&e.0)
                        )));
                    }
                }
                let mut err = ErrorDiagrama::new(sin_marcas(&e.0));
                err.1 = e.1;
                return Err(err);
            }
        };
        // Lo que deja un valor en blanco en el SVG: un renglón para completar o `____`.
        let huellas = |svg: &str| {
            svg.matches(r#"stroke-dasharray="3 2""#).count() + svg.matches("____").count()
        };
        for ruta in &blancos {
            if let Ok((otro, _)) =
                self.renderizar_interno(&sin_marca(ruta), tema_base, Some(&sufijo))
            {
                if otro == svg {
                    return Err(ErrorDiagrama::new(format!(
                        "{}: este diagrama no dibuja ese valor como texto, así que no se puede dejar en blanco",
                        ruta_legible(ruta)
                    )));
                }
                // Cambió el dibujo sin dejar un renglón: el campo leyó otro valor.
                if huellas(&svg) <= huellas(&otro) {
                    return Err(ErrorDiagrama::new(format!(
                        "{}: este diagrama no admite un valor en blanco ahí",
                        ruta_legible(ruta)
                    )));
                }
            }
        }
        Ok(svg)
    }

    /// El render, sin verificar los valores en blanco; devuelve también el sufijo de los `id`.
    fn renderizar_interno(
        &self,
        bloque: &Bloque,
        tema_base: &Theme,
        sufijo_fijo: Option<&str>,
    ) -> Result<(String, String), ErrorDiagrama> {
        let mut numeros_en_blanco = Vec::new();
        for val in bloque.values() {
            recolectar_numeros_en_blanco(val, &mut numeros_en_blanco);
        }
        let tipo_raw = bloque
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| ErrorDiagrama::new("el bloque tiene que tener 'type'"))?;
        let tipo = self.resolver_tipo(tipo_raw).ok_or_else(|| {
            ErrorDiagrama::new(format!(
                "tipo de bloque no soportado: {tipo_raw:?} (disponibles: {})",
                self.tipos().join(", ")
            ))
        })?;
        // Si el bloque usa un nombre calificado (`dominio/tipo`), normalizamos `type` al alias
        // interno para garantizar salida SVG idéntica byte a byte.
        let bloque_norm;
        let bloque = if tipo_raw != tipo {
            let mut copia = bloque.clone();
            copia.insert("type".into(), Value::String(tipo.to_string()));
            bloque_norm = copia;
            &bloque_norm
        } else {
            bloque
        };
        let render_fn = self.mapa.get(tipo).expect("tipo resuelto presente en mapa");
        let tema = if let Some(val) = bloque.get("theme") {
            Theme::from_value(val, tema_base)?
        } else if let Some(ink_saver) = bloque.get("inkSaver").and_then(Value::as_bool) {
            let mut t = Theme::para_tinta(ink_saver);
            t.typography = tema_base.typography.clone();
            t
        } else {
            tema_base.clone()
        };
        let canon = serde_json::to_string(bloque).unwrap_or_default();
        let sufijo = if let Some(s) = sufijo_fijo {
            s.to_string()
        } else if tema.es_default_clasico() {
            sha1_hex(canon.as_bytes())[..8].to_string()
        } else {
            let mut entrada = canon;
            entrada.push('|');
            entrada.push_str(&tema.huella());
            sha1_hex(entrada.as_bytes())[..8].to_string()
        };
        if pide_pagina(bloque) {
            return self.renderizar_pagina(
                bloque,
                tipo,
                render_fn,
                &tema,
                sufijo,
                numeros_en_blanco,
            );
        }
        let ctx = ContextoRender::para_tema(&tema, None, numeros_en_blanco);
        let mut lienzo = Lienzo::con_contexto(&tema, sufijo.clone(), ctx);
        let (ancho_raw, alto) = render_fn(&mut lienzo, bloque)?;
        if !ancho_raw.is_finite() || !alto.is_finite() || ancho_raw < 0.0 || alto < 0.0 {
            return Err(ErrorDiagrama::new(format!(
                "{tipo}: dimensiones de SVG inválidas ({ancho_raw}×{alto})"
            )));
        }
        let ancho = ancho_raw.max(lienzo.ancho_min);
        if !ancho.is_finite() || ancho < 0.0 {
            return Err(ErrorDiagrama::new(format!(
                "{tipo}: dimensiones de SVG inválidas ({ancho}×{alto})"
            )));
        }
        let m = 8.0_f64;
        let w_f = (ancho + 2.0 * m).ceil();
        let h_f = (alto + 2.0 * m).ceil();
        if !w_f.is_finite()
            || !h_f.is_finite()
            || w_f <= 0.0
            || h_f <= 0.0
            || w_f > MAX_SVG_DIM
            || h_f > MAX_SVG_DIM
        {
            return Err(ErrorDiagrama::new(format!(
                "{tipo}: dimensiones de SVG fuera de rango ({w_f}×{h_f})"
            )));
        }
        let w = w_f as i64;
        let h = h_f as i64;
        let mi = m as i64;
        let aria = bloque
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(tipo);
        let defs = format!(
            r#"<defs><marker id="flecha-main-{sufijo}" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="6.5" markerHeight="6.5" orient="auto-start-reverse"><path d="M 0 1.5 L 9 5 L 0 8.5 z" fill="{}"/></marker><marker id="flecha-sub-{sufijo}" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1.5 L 9 5 L 0 8.5 z" fill="{}"/></marker></defs>"#,
            tema.colors.accent_primary, tema.colors.stroke_sub
        );
        let total_partes: usize = lienzo.partes.iter().map(String::len).sum();
        let mut svg = String::with_capacity(512 + total_partes);
        let _ = write!(
            &mut svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" class="estructura" width="{w}" height="{h}" viewBox="{neg_m} {neg_m} {w} {h}" role="img" aria-label="{}">{defs}<rect x="{neg_m}" y="{neg_m}" width="{w}" height="{h}" fill="{}"/>"#,
            esc(aria),
            tema.colors.background,
            neg_m = -mi
        );
        for p in &lienzo.partes {
            svg.push_str(p);
        }
        svg.push_str("</svg>");
        Ok((svg, sufijo))
    }

    /// Un bloque con `page`: el diagrama (sin su título, que va al cajetín) en el área de dibujo
    /// de una hoja de tamaño físico.
    fn renderizar_pagina(
        &self,
        bloque: &Bloque,
        tipo: &str,
        render_fn: &RenderFn,
        tema: &Theme,
        sufijo: String,
        numeros_en_blanco: Vec<f64>,
    ) -> Result<(String, String), ErrorDiagrama> {
        let Some((medir, componer)) = self.pagina else {
            return Err(ErrorDiagrama::new(
                "el modo de página completa ('page') no está en esta versión de dibu: usá la CLI",
            ));
        };
        let pagina = medir(bloque)?;
        let mut interno = bloque.clone();
        for clave in ["title", "subtitle", "page"] {
            interno.remove(clave);
        }
        let ctx_contenido = ContextoRender::para_tema(
            tema,
            Some((pagina.area.2, pagina.area.3)),
            numeros_en_blanco.clone(),
        );
        let mut contenido = Lienzo::con_contexto(tema, sufijo.clone(), ctx_contenido);
        let (ancho, alto) = render_fn(&mut contenido, &interno)?;
        let ancho = ancho.max(contenido.ancho_min);
        if !ancho.is_finite()
            || !alto.is_finite()
            || ancho < 0.0
            || alto < 0.0
            || ancho > MAX_SVG_DIM
            || alto > MAX_SVG_DIM
        {
            return Err(ErrorDiagrama::new(format!(
                "{tipo}: dimensiones de SVG inválidas ({ancho}×{alto})"
            )));
        }
        let ctx_hoja = ContextoRender::para_tema(tema, None, numeros_en_blanco);
        let mut hoja = Lienzo::con_contexto(tema, sufijo.clone(), ctx_hoja);
        componer(&mut hoja, bloque, &pagina, contenido, (ancho, alto))?;
        let aria = bloque
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(tipo);
        let defs = format!(
            r#"<defs><marker id="flecha-main-{sufijo}" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="6.5" markerHeight="6.5" orient="auto-start-reverse"><path d="M 0 1.5 L 9 5 L 0 8.5 z" fill="{}"/></marker><marker id="flecha-sub-{sufijo}" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1.5 L 9 5 L 0 8.5 z" fill="{}"/></marker></defs>"#,
            tema.colors.accent_primary, tema.colors.stroke_sub
        );
        let (w, h) = (
            fmt_num_clean((pagina.ancho * 100.0).round() / 100.0),
            fmt_num_clean((pagina.alto * 100.0).round() / 100.0),
        );
        let total_partes: usize = hoja.partes.iter().map(String::len).sum();
        let mut svg = String::with_capacity(512 + total_partes);
        let _ = write!(
            &mut svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" class="estructura pagina" width="{}mm" height="{}mm" viewBox="0 0 {w} {h}" role="img" aria-label="{}">{defs}<rect x="0" y="0" width="{w}" height="{h}" fill="{}"/>"#,
            fmt_num_clean(pagina.ancho_mm),
            fmt_num_clean(pagina.alto_mm),
            esc(aria),
            tema.colors.background,
        );
        for p in &hoja.partes {
            svg.push_str(p);
        }
        svg.push_str("</svg>");
        Ok((svg, sufijo))
    }

    pub fn renderizar_bloque_markdown(
        &self,
        cuerpo: &str,
        tinta: bool,
    ) -> Result<String, ErrorDiagrama> {
        self.renderizar_bloque_markdown_con_tema(cuerpo, &Theme::para_tinta(tinta))
    }

    pub fn renderizar_bloque_markdown_con_tema(
        &self,
        cuerpo: &str,
        tema_base: &Theme,
    ) -> Result<String, ErrorDiagrama> {
        let exp = self.expandir_texto(cuerpo, None)?;
        let defecto = exp.align.unwrap_or(Alineacion::Left);
        let mut svgs = Vec::with_capacity(exp.bloques.len());
        let mut alineaciones = Vec::with_capacity(exp.bloques.len());
        for item in &exp.bloques {
            let al = alineacion_de_bloque(&item.bloque)
                .map_err(|e| item.ubicar_error(e))?
                .unwrap_or(defecto);
            let svg = self
                .renderizar_con_tema(&item.bloque, tema_base)
                .map_err(|e| item.ubicar_error(e))?;
            svgs.push(svg);
            alineaciones.push(al);
        }
        apilar_svgs_con_alineacion(&svgs, &alineaciones, defecto)
    }
}

/// Alineación horizontal al apilar múltiples diagramas en un mismo bloque/fence `dibu`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alineacion {
    #[default]
    Left,
    Center,
    Right,
}

impl Alineacion {
    pub fn desde_str(s: &str) -> Result<Self, ErrorDiagrama> {
        match s.trim().to_ascii_lowercase().as_str() {
            "left" | "izquierda" => Ok(Self::Left),
            "center" | "centre" | "centro" => Ok(Self::Center),
            "right" | "derecha" => Ok(Self::Right),
            otro => Err(ErrorDiagrama::new(format!(
                "'align' inválido: '{otro}' (valores: left, center, right)"
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

/// Lee el campo opcional `align` de un bloque individual.
pub fn alineacion_de_bloque(b: &Bloque) -> Result<Option<Alineacion>, ErrorDiagrama> {
    match b.get("align") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(Alineacion::desde_str(s)?)),
        Some(_) => Err(ErrorDiagrama::new(
            "'align' debe ser texto (left, center o right)",
        )),
    }
}

fn extraer_attr_int(svg: &str, nombre: &str) -> Result<i64, ErrorDiagrama> {
    let patron = format!(r#"{nombre}=""#);
    let idx = svg
        .find(&patron)
        .ok_or_else(|| ErrorDiagrama::new(format!("el SVG no tiene {nombre}")))?;
    let resto = &svg[idx + patron.len()..];
    let fin = resto
        .find('"')
        .ok_or_else(|| ErrorDiagrama::new(format!("atributo {nombre} mal formado")))?;
    resto[..fin]
        .parse::<i64>()
        .map_err(|_| ErrorDiagrama::new(format!("atributo {nombre} no es entero")))
}

/// Apila múltiples SVGs verticalmente con separación de 8px alineados a la izquierda (idéntico a `alucarD`).
pub fn apilar_svgs(svgs: &[String]) -> Result<String, ErrorDiagrama> {
    apilar_svgs_con_alineacion(svgs, &[], Alineacion::Left)
}

/// Apila múltiples SVGs verticalmente con separación de 8px aplicando alineación horizontal
/// (`left`, `center` o `right`) por bloque o por defecto.
pub fn apilar_svgs_con_alineacion(
    svgs: &[String],
    alineaciones: &[Alineacion],
    defecto: Alineacion,
) -> Result<String, ErrorDiagrama> {
    if svgs.is_empty() {
        return Err(ErrorDiagrama::new("no hay bloques para renderizar"));
    }
    if svgs.len() == 1 {
        let w = extraer_attr_int(&svgs[0], "width")?;
        let h = extraer_attr_int(&svgs[0], "height")?;
        if w <= 0 || h <= 0 || w > MAX_SVG_DIM_I64 || h > MAX_SVG_DIM_I64 {
            return Err(ErrorDiagrama::new(format!(
                "dimensiones de SVG inválidas ({w}×{h})"
            )));
        }
        return Ok(svgs[0].clone());
    }
    let mut ancho: i64 = 0;
    let mut dims: Vec<(i64, i64)> = Vec::with_capacity(svgs.len());
    for svg in svgs {
        let w = extraer_attr_int(svg, "width")?;
        let h = extraer_attr_int(svg, "height")?;
        if w <= 0 || h <= 0 || w > MAX_SVG_DIM_I64 || h > MAX_SVG_DIM_I64 {
            return Err(ErrorDiagrama::new(format!(
                "dimensiones de SVG inválidas al apilar ({w}×{h})"
            )));
        }
        ancho = ancho.max(w);
        dims.push((w, h));
    }
    let mut y: i64 = 0;
    let mut partes = Vec::with_capacity(svgs.len());
    for (i, (svg, (w, h))) in svgs.iter().zip(dims).enumerate() {
        let al = alineaciones.get(i).copied().unwrap_or(defecto);
        let x = match al {
            Alineacion::Left => 0,
            Alineacion::Center => (ancho - w) / 2,
            Alineacion::Right => ancho - w,
        };
        partes.push(svg.replacen("<svg ", &format!(r#"<svg x="{x}" y="{y}" "#), 1));
        y = y
            .checked_add(h)
            .and_then(|v| v.checked_add(8))
            .ok_or_else(|| ErrorDiagrama::new("desbordamiento de altura al apilar SVGs"))?;
    }
    let alto = y.checked_sub(8).unwrap_or(0).max(0);
    if alto > MAX_SVG_DIM_I64 {
        return Err(ErrorDiagrama::new("altura total apilada fuera de rango"));
    }
    Ok(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{ancho}" height="{alto}" viewBox="0 0 {ancho} {alto}">{}</svg>"#,
        partes.concat()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lienzo::nombre_svg;

    #[test]
    fn nombre_svg_coincide_con_sha1_del_cuerpo_recortado() {
        let n1 = nombre_svg("type: array\nvalues: [1, 2]\n");
        let n2 = nombre_svg("  \ntype: array\nvalues: [1, 2]\n  ");
        assert_eq!(n1, n2);
        assert!(n1.starts_with("estructura-"));
        assert!(n1.ends_with(".svg"));
        assert_eq!(n1.len(), "estructura-".len() + 12 + ".svg".len());
    }

    #[test]
    fn leer_bloques_acepta_objeto_lista_y_blocks() {
        assert_eq!(leer_bloques("type: array\nvalues: [1]").unwrap().len(), 1);
        assert_eq!(
            leer_bloques("- type: array\n- type: stack").unwrap().len(),
            2
        );
        assert_eq!(
            leer_bloques("blocks:\n  - type: array\n  - type: tree")
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn escape_xml_basico() {
        assert_eq!(
            esc("a < b & c > \"d\""),
            "a &lt; b &amp; c &gt; &quot;d&quot;"
        );
    }

    #[test]
    fn escape_xml_filtra_c0_y_nonchars() {
        let entrada = "a\x00\x01\x08\x0b\x0c\x0e\x1fb\u{fffe}c\u{ffff}d\t\n\re";
        assert_eq!(esc(entrada), "abcd\t\n\re");
    }

    #[test]
    fn leer_bloques_acepta_bom_utf8() {
        let bloques = leer_bloques("\u{feff}type: array\nvalues: [1, 2]\n").unwrap();
        assert_eq!(bloques.len(), 1);
        assert_eq!(bloques[0]["type"], "array");
    }

    #[test]
    fn renderizar_rechaza_dimensiones_invalidas_o_desbordantes() {
        let mut reg = Registro::new();
        reg.registrar("nan_w", |_, _| Ok((f64::NAN, 10.0)));
        reg.registrar("inf_h", |_, _| Ok((10.0, f64::INFINITY)));
        reg.registrar("neg_h", |_, _| Ok((100.0, -50.0)));
        reg.registrar("huge_h", |_, _| Ok((100.0, 1e30)));
        for t in ["nan_w", "inf_h", "neg_h", "huge_h"] {
            let mut b = Bloque::new();
            b.insert("type".into(), Value::String(t.into()));
            assert!(reg.renderizar(&b, true).is_err(), "{t} debía fallar");
        }
    }

    #[test]
    fn apilar_svgs_rechaza_overflow_i64_sin_panic() {
        let s1 = format!(r#"<svg width="100" height="{}"></svg>"#, i64::MAX);
        let s2 = r#"<svg width="100" height="20"></svg>"#.to_string();
        assert!(apilar_svgs(&[s1.clone(), s2]).is_err());
        assert!(apilar_svgs(&[s1]).is_err());
    }

    #[test]
    fn apilar_svgs_con_alineacion_calcula_offsets_x() {
        let s1 = r#"<svg width="100" height="40"></svg>"#.to_string();
        let s2 = r#"<svg width="300" height="50"></svg>"#.to_string();
        let s3 = r#"<svg width="120" height="30"></svg>"#.to_string();

        let centro =
            apilar_svgs_con_alineacion(&[s1.clone(), s2.clone()], &[], Alineacion::Center).unwrap();
        assert!(centro.contains(r#"<svg x="100" y="0" width="100""#));
        assert!(centro.contains(r#"<svg x="0" y="48" width="300""#));

        let der =
            apilar_svgs_con_alineacion(&[s1.clone(), s2.clone()], &[], Alineacion::Right).unwrap();
        assert!(der.contains(r#"<svg x="200" y="0" width="100""#));
        assert!(der.contains(r#"<svg x="0" y="48" width="300""#));

        let mixto = apilar_svgs_con_alineacion(
            &[s1, s2, s3],
            &[Alineacion::Left, Alineacion::Center, Alineacion::Right],
            Alineacion::Left,
        )
        .unwrap();
        assert!(mixto.contains(r#"<svg x="0" y="0" width="100""#));
        assert!(mixto.contains(r#"<svg x="0" y="48" width="300""#));
        assert!(mixto.contains(r#"<svg x="180" y="106" width="120""#));
    }

    #[test]
    fn documento_con_align_raiz_y_defaults() {
        let doc = crate::leer_documento_con_span(
            "align: center\nblocks:\n  - { type: a }\n  - { type: b, align: right }\n",
        )
        .unwrap();
        assert_eq!(doc.align, Some(Alineacion::Center));
        let exp = crate::expandir_documento(&doc, None, None).unwrap();
        assert_eq!(exp.align, Some(Alineacion::Center));
        assert_eq!(
            alineacion_de_bloque(&exp.bloques[1].bloque).unwrap(),
            Some(Alineacion::Right)
        );
        assert!(crate::leer_documento_con_span("align: diagonal\nblocks: []\n").is_err());
    }
}
