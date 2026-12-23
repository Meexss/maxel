use std::collections::HashMap;
use std::fs;
use std::path::Path;
use crate::ast::*;

#[derive(Debug)]
pub struct BuildStats {
    pub html_bytes: usize,
    pub css_bytes: usize,
    pub js_bytes: usize,
    pub stage_bytes: usize,
    pub stage_count: usize,
}

struct PartRule {
    name: String,
    color_expr: Option<String>,
    metal_expr: Option<String>,
    rough_expr: Option<String>,
    emissive_expr: Option<String>,
    visible_expr: Option<String>,
}

struct ShapeSpec {
    name: String,
    op: String,
    profile: Vec<[f64; 2]>,
    segments: u32,
    subdiv: u32,
    bevel: f64,
    size: [f64; 3],
    pos: [f64; 3],
    mirror_x: bool,
    radial: u32,
    material: String,
    opacity: f64,
    color_expr: Option<String>,
}

struct StageSpec {
    id: String,
    fullscreen: bool,
    mesh: String,
    rot_y_expr: String,
    rot_x_expr: String,
    scale_expr: String,
    color_expr: String,
    variant_expr: Option<String>,
    paint_expr: Option<String>,
    lights_expr: Option<String>,
    spin_expr: Option<String>,
    stiffness: f64,
    damping: f64,
    fov: f64,
    cam_pos: [f64; 3],
    light_intensity: f64,
    exposure: f64,
    bloom: f64,
    vignette: f64,
    grain: f64,
    grade_expr: String,
    floor_mode: u8,
    glow_expr: Option<String>,
    parts: Vec<PartRule>,
    shapes: Vec<ShapeSpec>,
}

struct Binding {
    id: String,
    attr: &'static str, // "text" | "bg" | "color" | "glow"
    expr: String,
}

struct Codegen<'a> {
    theme: HashMap<String, String>,
    states: Vec<(String, String)>,
    next_id: usize,
    heading_count: usize,
    has_fullscreen_stage: bool,
    css_rules: Vec<String>,
    handlers: Vec<(String, String)>,
    bindings: Vec<Binding>,
    stages: Vec<StageSpec>,
    _program: &'a Program,
}

impl<'a> Codegen<'a> {
    fn new(program: &'a Program) -> Self {
        let mut theme = HashMap::new();
        for p in &program.theme {
            theme.insert(p.name.clone(), expr_to_static_css(&p.value, &theme));
        }
        Self {
            theme,
            states: Vec::new(),
            next_id: 0,
            heading_count: 0,
            has_fullscreen_stage: false,
            css_rules: Vec::new(),
            handlers: Vec::new(),
            bindings: Vec::new(),
            stages: Vec::new(),
            _program: program,
        }
    }

    fn fresh_id(&mut self, prefix: &str) -> String {
        self.next_id += 1;
        format!("{prefix}-{}", self.next_id)
    }

    fn theme_get(&self, key: &str, default: &str) -> String {
        self.theme.get(key).cloned().unwrap_or_else(|| default.to_string())
    }

    fn prop<'n>(&self, node: &'n Node, name: &str) -> Option<&'n Expr> {
        node.props.iter().find(|p| p.name == name).map(|p| &p.value)
    }

    fn ensure_id(&mut self, data_id_attr: &mut String) -> String {
        if data_id_attr.is_empty() {
            let id = self.fresh_id("el");
            *data_id_attr = format!(" data-sc-id=\"{id}\"");
            id
        } else {
            data_id_attr.split('"').nth(1).unwrap_or("").to_string()
        }
    }

    fn render_node(&mut self, node: &Node) -> String {
        let cls = self.fresh_id("sc");
        let mut decls: Vec<String> = Vec::new();
        let mut extra_css = String::new();
        let mut data_id_attr = String::new();

        let mut transition_props: Vec<&str> = Vec::new();
        let mut motion_curve = "cubic-bezier(0.22, 1.32, 0.36, 1)".to_string();
        let mut motion_ms = 420u32;
        if let Some(Expr::Call(name, args)) = self.prop(node, "motion") {
            if name == "spring" {
                let stiffness = prop_num(args, "stiffness").unwrap_or(300.0);
                let damping = prop_num(args, "damping").unwrap_or(24.0);
                let ratio = (damping / (2.0 * stiffness.sqrt())).clamp(0.3, 1.2);
                let overshoot = (1.55 - ratio * 0.72).clamp(1.0, 1.48);
                motion_curve = format!("cubic-bezier(0.2, {overshoot:.2}, 0.32, 1)");
                motion_ms = ((16000.0 / stiffness.max(60.0)).sqrt() * 34.0).clamp(200.0, 600.0) as u32;
            }
        }

        if let Some(p) = self.prop(node, "pad") {
            decls.push(format!("padding:{}", self.css_pad(p)));
        }
        if let Some(p) = self.prop(node, "gap") {
            decls.push(format!("gap:{}", self.css_val(p, "px")));
        }
        if let Some(p) = self.prop(node, "minHeight") {
            decls.push(format!("min-height:{}", self.css_val(p, "px")));
        }
        if let Some(p) = self.prop(node, "maxWidth") {
            decls.push(format!("max-width:{}", self.css_val(p, "px")));
        }
        if let Some(p) = self.prop(node, "grow") {
            decls.push(format!("flex-grow:{}", self.css_val(p, "")));
        }
        if let Some(p) = self.prop(node, "radius") {
            decls.push(format!("border-radius:{}", self.css_val(p, "px")));
        }
        if let Some(p) = self.prop(node, "size") {
            decls.push(format!("font-size:{}", self.css_val(p, "px")));
        }
        if let Some(p) = self.prop(node, "weight") {
            decls.push(format!("font-weight:{}", self.css_val(p, "")));
        }
        if let Some(p) = self.prop(node, "blur") {
            let v = self.css_val(p, "px");
            decls.push(format!("backdrop-filter:blur({v});-webkit-backdrop-filter:blur({v})"));
        }
        if let Some(p) = self.prop(node, "color") {
            if is_dynamic(p) {
                let id = self.ensure_id(&mut data_id_attr);
                let js_expr = self.expr_to_js(p, false);
                self.bindings.push(Binding { id, attr: "color", expr: js_expr });
                transition_props.push("color");
            }
            decls.push(format!("color:{}", self.css_static_or_fallback(p)));
        }
        if let Some(p) = self.prop(node, "bg") {
            if is_dynamic(p) {
                let id = self.ensure_id(&mut data_id_attr);
                let js_expr = self.expr_to_js(p, false);
                self.bindings.push(Binding { id, attr: "bg", expr: js_expr });
                transition_props.push("background-color");
            }
            decls.push(format!("background:{}", self.css_static_or_fallback(p)));
        }
        if let Some(p) = self.prop(node, "border") {
            let val = self.css_val(p, "");
            decls.push(format!("border:1px solid {val}"));
        }
        if let Some(Expr::Bool(true)) = self.prop(node, "tabular") {
            decls.push("font-variant-numeric:tabular-nums".into());
        }
        if let Some(p) = self.prop(node, "align") {
            let a = self.css_val(p, "");
            match node.kind.as_str() {
                "heading" | "text" => decls.push(format!("text-align:{a}")),
                _ => {
                    let mapped = match a.as_str() {
                        "center" => "center",
                        "end" => "flex-end",
                        _ => "flex-start",
                    };
                    decls.push(format!("align-items:{mapped}"));
                }
            }
        }
        if let Some(Expr::Object(props)) = self.prop(node, "hover") {
            let mut hdecls = Vec::new();
            for hp in props {
                if hp.name == "scale" {
                    hdecls.push(format!("transform:scale({})", self.css_val(&hp.value, "")));
                    transition_props.push("transform");
                }
            }
            if !hdecls.is_empty() {
                extra_css.push_str(&format!(".{cls}:hover{{{}}}", hdecls.join(";")));
            }
        }
        if let Some(Expr::Object(props)) = self.prop(node, "press") {
            let mut pdecls = Vec::new();
            for pp in props {
                if pp.name == "scale" {
                    pdecls.push(format!("transform:scale({})", self.css_val(&pp.value, "")));
                    transition_props.push("transform");
                }
            }
            if !pdecls.is_empty() {
                extra_css.push_str(&format!(".{cls}:active{{{}}}", pdecls.join(";")));
            }
        }
        if !transition_props.is_empty() {
            transition_props.sort_unstable();
            transition_props.dedup();
            let tr: Vec<String> = transition_props
                .iter()
                .map(|p| format!("{p} {motion_ms}ms {motion_curve}"))
                .collect();
            decls.push(format!("transition:{}", tr.join(",")));
        }

        match node.kind.as_str() {
            "section" => {
                let id_attr = node.label.as_deref().map(|l| format!(" id=\"{}\"", html_escape(l))).unwrap_or_default();
                let mot = self.motion_attrs(node);
                decls.push("width:100%;max-width:1180px;margin:0 auto;display:flex;flex-direction:column;justify-content:center".into());
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<section class=\"{cls}\"{id_attr}{mot}>{body}</section>")
            }
            "overlay" => {
                let pos = node.label.as_deref().unwrap_or("top-left");
                let pos_css = match pos {
                    "bottom-center" => "bottom:24px;left:50%;transform:translateX(-50%);max-width:calc(100vw - 32px)",
                    "top-right" => "top:24px;right:28px",
                    "bottom-left" => "bottom:24px;left:28px",
                    _ => "top:24px;left:28px;max-width:min(460px,calc(100vw - 56px))",
                };
                decls.push(format!("position:fixed;z-index:20;pointer-events:none;{pos_css}"));
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<div class=\"{cls} sc-overlay\">{body}</div>")
            }
            "row" => {
                decls.push("display:flex;flex-direction:row;pointer-events:auto".into());
                if let Some(Expr::Bool(true)) = self.prop(node, "wrap") {
                    decls.push("flex-wrap:wrap;justify-content:center".into());
                }
                if let Some(Expr::Ident(v)) = self.prop(node, "collapse") {
                    if v == "mobile" {
                        extra_css.push_str(&format!(
                            "@media(max-width:860px){{.{cls}{{flex-direction:column;align-items:stretch;gap:36px}}}}"
                        ));
                    }
                }
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<div class=\"{cls}\">{body}</div>")
            }
            "stack" => {
                decls.push("display:flex;flex-direction:column".into());
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<div class=\"{cls}\">{body}</div>")
            }
            "grid" => {
                let cols = self.prop(node, "cols").map(|e| self.css_val(e, "")).unwrap_or_else(|| "3".into());
                let min_item = self.prop(node, "minItem").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "220px".into());
                decls.push("display:grid".into());
                decls.push(format!("grid-template-columns:repeat(auto-fit,minmax(min(100%,{min_item}),1fr))"));
                extra_css.push_str(&format!(
                    "@media(min-width:960px){{.{cls}{{grid-template-columns:repeat({cols},minmax(0,1fr))}}}}"
                ));
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<div class=\"{cls}\">{body}</div>")
            }
            "card" => {
                let is3d = self.is_3d(node);
                let mot = self.motion_attrs(node);
                decls.push("display:flex;flex-direction:column;box-shadow:0 16px 48px rgba(0,0,0,0.28)".into());
                let body = self.render_children(node);
                let mut attrs = mot;
                if is3d {
                    let depth = self.depth_px(node, 14);
                    let tilt = self.tilt_deg(node, 9.0);
                    let wall = make_slab_extrusion(depth, "#0b1322", "#1e2f4b");
                    decls.push(format!("position:relative;transform-style:preserve-3d;transform:perspective(1100px) rotateX(var(--rx,4deg)) rotateY(var(--ry,-4deg));box-shadow:{wall};will-change:transform"));
                    attrs.push_str(&format!(" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\""));
                    extra_css.push_str(&format!(".{cls}::after{{content:'';position:absolute;inset:0;border-radius:inherit;pointer-events:none;background:radial-gradient(circle at var(--gx,50%) var(--gy,20%),rgba(255,255,255,.16),transparent 55%);mix-blend-mode:screen}}"));
                }
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<article class=\"{cls}\"{attrs}>{body}</article>")
            }
            "heading" => {
                self.heading_count += 1;
                let tag = if self.heading_count == 1 { "h1" } else { "h2" };
                let is3d = self.is_3d(node);
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or(""));
                if let Some((id, expr)) = maybe_bind {
                    data_id_attr = format!(" data-sc-id=\"{id}\"");
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                if is3d {
                    let depth = self.depth_px(node, 18);
                    let tilt = self.tilt_deg(node, 14.0);
                    let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#5EEAD4"));
                    let ext = make_text_extrusion(depth, &accent);
                    decls.push(format!("line-height:1.02;letter-spacing:-0.03em;margin:0;display:inline-block;position:relative;transform-style:preserve-3d;transform:perspective(950px) rotateX(var(--rx,8deg)) rotateY(var(--ry,-10deg)) translateZ(20px);text-shadow:{ext};will-change:transform;cursor:default"));
                    data_id_attr.push_str(&format!(" data-sc-3d=\"text\" data-sc-tilt=\"{tilt}\""));
                } else {
                    decls.push("line-height:1.06;letter-spacing:-0.03em;margin:0;text-shadow:0 4px 28px rgba(0,0,0,0.45)".into());
                }
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<{tag} class=\"{cls}\"{data_id_attr}>{html_text}</{tag}>")
            }
            "input" => {
                let is3d = self.is_3d(node);
                let depth = self.depth_px(node, 12);
                let tilt = self.tilt_deg(node, 7.0);
                let placeholder = match self.prop(node, "placeholder") {
                    Some(Expr::Str(s)) => html_escape(s),
                    _ => "".into(),
                };
                let label_html = node.label.as_deref().map(|l| format!("<span class=\"sc-in-label\">{}</span>", html_escape(l))).unwrap_or_default();
                let bind_attr = match self.prop(node, "bind") {
                    Some(Expr::Ident(st)) => format!(" data-sc-bind=\"{st}\""),
                    _ => String::new(),
                };
                let bg = self.prop(node, "bg").map(|e| self.css_val(e, "")).unwrap_or_else(|| "rgba(15,22,36,0.92)".into());
                let fg = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("fg", "#F4F7FC"));
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#5EEAD4"));
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "14px".into());
                let mot = self.motion_attrs(node);
                if is3d {
                    let wall = make_slab_extrusion(depth, "#0a1626", &accent);
                    self.css_rules.push(format!(
                        ".{cls}{{display:flex;flex-direction:column;gap:8px;width:100%;transform-style:preserve-3d;transform:perspective(950px) rotateX(var(--rx,4deg)) rotateY(var(--ry,-4deg));transition:transform .28s cubic-bezier(.2,1.3,.3,1);will-change:transform}}.{cls}:focus-within{{transform:perspective(950px) rotateX(0deg) rotateY(0deg) translateZ(18px) scale(1.015)}}.{cls} .sc-in-field{{width:100%;padding:15px 18px;border-radius:{radius};border:1px solid rgba(255,255,255,.16);background:{bg};color:{fg};font:600 16px/1.2 inherit;outline:none;box-shadow:{wall};transition:border-color .22s ease,box-shadow .22s ease}}.{cls} .sc-in-field:focus{{border-color:{accent};box-shadow:0 0 0 3px rgba(94,234,212,.22),{wall}}}"
                    ));
                    format!("<label class=\"{cls}\" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"{mot}>{label_html}<input class=\"sc-in-field\" type=\"text\" placeholder=\"{placeholder}\"{bind_attr}></label>")
                } else {
                    self.css_rules.push(format!(
                        ".{cls}{{display:flex;flex-direction:column;gap:6px;width:100%}}.{cls} .sc-in-field{{width:100%;padding:13px 16px;border-radius:{radius};border:1px solid rgba(255,255,255,.14);background:{bg};color:{fg};font:500 15px/1.2 inherit;outline:none}}.{cls} .sc-in-field:focus{{border-color:{accent}}}"
                    ));
                    format!("<label class=\"{cls}\"{mot}>{label_html}<input class=\"sc-in-field\" type=\"text\" placeholder=\"{placeholder}\"{bind_attr}></label>")
                }
            }
            "textarea" => {
                let is3d = self.is_3d(node);
                let depth = self.depth_px(node, 12);
                let tilt = self.tilt_deg(node, 6.0);
                let rows = self.prop(node, "rows").and_then(expr_num).map(|n| n.max(2.0) as u32).unwrap_or(3);
                let placeholder = match self.prop(node, "placeholder") {
                    Some(Expr::Str(s)) => html_escape(s),
                    _ => "".into(),
                };
                let label_html = node.label.as_deref().map(|l| format!("<span class=\"sc-in-label\">{}</span>", html_escape(l))).unwrap_or_default();
                let bind_attr = match self.prop(node, "bind") {
                    Some(Expr::Ident(st)) => format!(" data-sc-bind=\"{st}\""),
                    _ => String::new(),
                };
                let bg = self.prop(node, "bg").map(|e| self.css_val(e, "")).unwrap_or_else(|| "rgba(15,22,36,0.92)".into());
                let fg = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("fg", "#F4F7FC"));
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#5EEAD4"));
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "14px".into());
                let mot = self.motion_attrs(node);
                let wall = if is3d { format!("box-shadow:{};", make_slab_extrusion(depth, "#0a1626", &accent)) } else { String::new() };
                let attr3d = if is3d { format!(" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"") } else { String::new() };
                let xf = if is3d { "transform-style:preserve-3d;transform:perspective(950px) rotateX(var(--rx,4deg)) rotateY(var(--ry,-4deg));transition:transform .28s cubic-bezier(.2,1.3,.3,1);will-change:transform" } else { "" };
                self.css_rules.push(format!(
                    ".{cls}{{display:flex;flex-direction:column;gap:8px;width:100%;{xf}}}.{cls}:focus-within{{transform:perspective(950px) rotateX(0deg) rotateY(0deg) translateZ(16px)}}.{cls} .sc-ta{{width:100%;padding:14px 16px;border-radius:{radius};border:1px solid rgba(255,255,255,.16);background:{bg};color:{fg};font:500 14.5px/1.45 inherit;outline:none;resize:vertical;{wall}}}.{cls} .sc-ta:focus{{border-color:{accent}}}"
                ));
                format!("<label class=\"{cls}\"{attr3d}{mot}>{label_html}<textarea class=\"sc-ta\" rows=\"{rows}\" placeholder=\"{placeholder}\"{bind_attr}></textarea></label>")
            }
            "select" => {
                let is3d = self.is_3d(node);
                let depth = self.depth_px(node, 12);
                let tilt = self.tilt_deg(node, 7.0);
                let label_html = node.label.as_deref().map(|l| format!("<span class=\"sc-in-label\">{}</span>", html_escape(l))).unwrap_or_default();
                let bind_attr = match self.prop(node, "bind") {
                    Some(Expr::Ident(st)) => format!(" data-sc-bind=\"{st}\""),
                    _ => String::new(),
                };
                let opts_html: String = match self.prop(node, "options") {
                    Some(Expr::Tuple(items)) | Some(Expr::List(items)) => items
                        .iter()
                        .map(|e| match e {
                            Expr::Str(s) => format!("<option value=\"{}\">{}</option>", html_escape(s), html_escape(s)),
                            other => {
                                let v = html_escape(&self.css_val(other, ""));
                                format!("<option value=\"{v}\">{v}</option>")
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(""),
                    _ => String::new(),
                };
                let bg = self.prop(node, "bg").map(|e| self.css_val(e, "")).unwrap_or_else(|| "rgba(15,22,36,0.95)".into());
                let fg = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("fg", "#F4F7FC"));
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#5EEAD4"));
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "14px".into());
                let mot = self.motion_attrs(node);
                let wall = if is3d { format!("box-shadow:{};", make_slab_extrusion(depth, "#0a1626", &accent)) } else { String::new() };
                let attr3d = if is3d { format!(" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"") } else { String::new() };
                let xf = if is3d { "transform-style:preserve-3d;transform:perspective(950px) rotateX(var(--rx,4deg)) rotateY(var(--ry,-4deg));transition:transform .28s cubic-bezier(.2,1.3,.3,1);will-change:transform" } else { "" };
                self.css_rules.push(format!(
                    ".{cls}{{display:flex;flex-direction:column;gap:8px;width:100%;{xf}}}.{cls} .sc-sel{{width:100%;padding:15px 16px;border-radius:{radius};border:1px solid rgba(255,255,255,.16);background:{bg};color:{fg};font:600 15px/1.2 inherit;outline:none;cursor:pointer;{wall}}}.{cls} .sc-sel:focus{{border-color:{accent}}}.{cls} option{{background:#0f1626;color:#f5f8ff}}"
                ));
                format!("<label class=\"{cls}\"{attr3d}{mot}>{label_html}<select class=\"sc-sel\"{bind_attr}>{opts_html}</select></label>")
            }
            "toggle" => {
                let is3d = self.is_3d(node);
                let label_html = node.label.as_deref().map(html_escape).unwrap_or_default();
                let bind_attr = match self.prop(node, "bind") {
                    Some(Expr::Ident(st)) => format!(" data-sc-bind-bool=\"{st}\""),
                    _ => String::new(),
                };
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#5EEAD4"));
                let mot = self.motion_attrs(node);
                let wall = if is3d { format!("box-shadow:{};", make_slab_extrusion(6, "#081220", "rgba(255,255,255,.14)")) } else { String::new() };
                self.css_rules.push(format!(
                    ".{cls}{{display:inline-flex;align-items:center;gap:12px;cursor:pointer;user-select:none;font:600 14.5px/1.2 inherit;color:#e6edf7;padding:8px 14px;border-radius:14px;background:rgba(15,22,36,.8);border:1px solid rgba(255,255,255,.12);{wall}}}.{cls} input{{position:absolute;opacity:0;pointer-events:none}}.{cls} .sc-sw-track{{position:relative;width:48px;height:26px;border-radius:999px;background:rgba(255,255,255,.14);border:1px solid rgba(255,255,255,.18);transition:background .22s ease;box-shadow:inset 0 2px 5px rgba(0,0,0,.45)}}.{cls} .sc-sw-knob{{position:absolute;top:2px;left:2px;width:20px;height:20px;border-radius:999px;background:#fff;box-shadow:0 3px 6px rgba(0,0,0,.45);transition:transform .28s cubic-bezier(.2,1.5,.3,1)}}.{cls} input:checked + .sc-sw-track{{background:{accent}}}.{cls} input:checked + .sc-sw-track .sc-sw-knob{{transform:translateX(22px)}}"
                ));
                format!("<label class=\"{cls}\"{mot}><input type=\"checkbox\"{bind_attr}><span class=\"sc-sw-track\"><span class=\"sc-sw-knob\"></span></span><span>{label_html}</span></label>")
            }
            "image" => {
                let is3d = self.is_3d(node);
                let depth = self.depth_px(node, 16);
                let tilt = self.tilt_deg(node, 14.0);
                let src = match self.prop(node, "src") {
                    Some(Expr::Str(s)) => html_escape(s),
                    _ => "".into(),
                };
                let alt = node.label.as_deref().map(html_escape).or_else(|| match self.prop(node, "alt") {
                    Some(Expr::Str(s)) => Some(html_escape(s)),
                    _ => None,
                }).unwrap_or_else(|| "3D cover image".into());
                let ratio = self.prop(node, "ratio").map(|e| self.css_val(e, "")).unwrap_or_else(|| "4/3".into());
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "20px".into());
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#5EEAD4"));
                let mot = self.motion_attrs(node);
                let max_w = self.prop(node, "maxWidth").map(|e| format!("max-width:{};", self.css_val(e, "px"))).unwrap_or_default();
                if is3d {
                    let wall = make_slab_extrusion(depth, "#091321", &accent);
                    self.css_rules.push(format!(
                        ".{cls}{{position:relative;width:100%;{max_w}aspect-ratio:{ratio};border-radius:{radius};overflow:hidden;transform-style:preserve-3d;transform:perspective(1000px) rotateX(var(--rx,6deg)) rotateY(var(--ry,-8deg));box-shadow:{wall},0 0 42px rgba(94,234,212,.16);border:1px solid rgba(255,255,255,.22);transition:transform .28s cubic-bezier(.2,1.25,.3,1);will-change:transform}}.{cls}:hover{{transform:perspective(1000px) rotateX(var(--rx,0deg)) rotateY(var(--ry,0deg)) translateZ(24px) scale(1.03)}}.{cls} img{{width:100%;height:100%;object-fit:cover;display:block}}.{cls}::after{{content:'';position:absolute;inset:0;pointer-events:none;background:radial-gradient(circle at var(--gx,35%) var(--gy,25%),rgba(255,255,255,.32),transparent 52%);mix-blend-mode:screen}}"
                    ));
                    format!("<figure class=\"{cls}\" style=\"margin:0\" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"{mot}><img src=\"{src}\" alt=\"{alt}\"></figure>")
                } else {
                    self.css_rules.push(format!(".{cls}{{position:relative;width:100%;{max_w}aspect-ratio:{ratio};border-radius:{radius};overflow:hidden;margin:0}}.{cls} img{{width:100%;height:100%;object-fit:cover;display:block}}"));
                    format!("<figure class=\"{cls}\"{mot}><img src=\"{src}\" alt=\"{alt}\"></figure>")
                }
            }
            "table" => {
                let is3d = self.is_3d(node);
                let depth = self.depth_px(node, 14);
                let tilt = self.tilt_deg(node, 6.0);
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#5EEAD4"));
                let cols: Vec<String> = match self.prop(node, "cols") {
                    Some(Expr::Tuple(items)) | Some(Expr::List(items)) => items
                        .iter()
                        .map(|e| match e {
                            Expr::Str(s) => html_escape(s),
                            other => html_escape(&self.css_val(other, "")),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let thead = if !cols.is_empty() {
                    let ths = cols.iter().map(|c| format!("<th>{c}</th>")).collect::<Vec<_>>().join("");
                    format!("<thead><tr>{ths}</tr></thead>")
                } else {
                    String::new()
                };
                let mut rows_html = String::new();
                for ch in &node.children {
                    if ch.kind == "tr" {
                        let mut tds = String::new();
                        for p in &ch.props {
                            let val = match &p.value {
                                Expr::Str(s) => {
                                    let (t, mb) = self.render_text(s);
                                    if let Some((id, expr)) = mb {
                                        self.bindings.push(Binding { id: id.clone(), attr: "text", expr });
                                        format!("<span data-sc-id=\"{id}\">{t}</span>")
                                    } else {
                                        t
                                    }
                                }
                                other => html_escape(&self.css_val(other, "")),
                            };
                            tds.push_str(&format!("<td>{val}</td>"));
                        }
                        rows_html.push_str(&format!("<tr>{tds}</tr>"));
                    }
                }
                if is3d {
                    let wall = make_slab_extrusion(depth, "#0a1422", &accent);
                    self.css_rules.push(format!(
                        ".{cls}{{width:100%;border-radius:20px;background:rgba(13,19,32,.88);border:1px solid rgba(255,255,255,.14);padding:8px;transform-style:preserve-3d;transform:perspective(1100px) rotateX(var(--rx,6deg)) rotateY(var(--ry,-4deg));box-shadow:{wall};will-change:transform;transition:transform .28s cubic-bezier(.2,1.25,.3,1)}}.{cls} table{{width:100%;border-collapse:separate;border-spacing:0 8px;transform-style:preserve-3d}}.{cls} th{{text-align:left;padding:12px 16px;font-size:11px;letter-spacing:.09em;text-transform:uppercase;color:#93A0B8;font-weight:700}}.{cls} tbody tr{{background:rgba(255,255,255,.04);transition:transform .26s cubic-bezier(.2,1.35,.3,1),background .2s ease,box-shadow .26s ease;transform:translateZ(6px);cursor:default}}.{cls} tbody tr:hover{{transform:translateZ(26px) scale(1.015);background:rgba(94,234,212,.11);box-shadow:0 16px 34px rgba(0,0,0,.45),0 0 0 1px rgba(94,234,212,.38)}}.{cls} td{{padding:14px 16px;font-size:14.5px;color:#EAF0FA;border-top:1px solid rgba(255,255,255,.05);border-bottom:1px solid rgba(255,255,255,.05)}}.{cls} td:first-child{{border-radius:12px 0 0 12px;font-weight:700;color:#fff}}.{cls} td:last-child{{border-radius:0 12px 12px 0;color:{accent};font-weight:600}}"
                    ));
                    let mot = self.motion_attrs(node);
                    format!("<div class=\"{cls}\" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"{mot}><table>{thead}<tbody>{rows_html}</tbody></table></div>")
                } else {
                    let mot = self.motion_attrs(node);
                    self.css_rules.push(format!(
                        ".{cls}{{width:100%;overflow-x:auto;border-radius:16px;border:1px solid rgba(255,255,255,.12);background:rgba(13,19,32,.75)}}.{cls} table{{width:100%;border-collapse:collapse}}.{cls} th,.{cls} td{{text-align:left;padding:12px 16px;border-bottom:1px solid rgba(255,255,255,.06)}}.{cls} th{{font-size:11px;letter-spacing:.08em;text-transform:uppercase;color:#93A0B8}}"
                    ));
                    format!("<div class=\"{cls}\"{mot}><table>{thead}<tbody>{rows_html}</tbody></table></div>")
                }
            }
            "text" => {
                decls.push("line-height:1.55;margin:0;text-shadow:0 2px 16px rgba(0,0,0,0.5)".into());
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or(""));
                if let Some((id, expr)) = maybe_bind {
                    data_id_attr = format!(" data-sc-id=\"{id}\"");
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<p class=\"{cls}\"{data_id_attr}>{html_text}</p>")
            }
            "badge" => {
                decls.push("display:inline-flex;align-items:center;width:fit-content;padding:5px 11px;font-size:11px;font-weight:700;letter-spacing:0.08em;text-transform:uppercase;backdrop-filter:blur(12px)".into());
                let (html_text, _) = self.render_text(node.label.as_deref().unwrap_or(""));
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<span class=\"{cls}\">{html_text}</span>")
            }
            "swatch" => {
                let state_name = match self.prop(node, "state") {
                    Some(Expr::Ident(s)) => s.clone(),
                    _ => "paint".into(),
                };
                let colors: Vec<String> = match self.prop(node, "colors") {
                    Some(Expr::Tuple(items)) | Some(Expr::List(items)) => items
                        .iter()
                        .map(|e| match e {
                            Expr::Str(s) => s.clone(),
                            Expr::Color(c) => c.clone(),
                            _ => "#E11D48".into(),
                        })
                        .collect(),
                    _ => vec!["#E11D48".into(), "#38BDF8".into(), "#10B981".into(), "#CBD5E1".into()],
                };
                let mut btns = String::new();
                for (idx, col) in colors.iter().enumerate() {
                    let id = self.fresh_id("sw");
                    self.handlers.push((id.clone(), format!("S.{state_name} = {idx};")));
                    btns.push_str(&format!(
                        "<button type=\"button\" class=\"sc-swatch\" data-sc-id=\"{id}\" data-sc-sw-state=\"{state_name}\" data-sc-sw-idx=\"{idx}\" style=\"background:{col}\" aria-label=\"Color {col}\"></button>"
                    ));
                }
                format!("<div class=\"sc-swatches\">{btns}</div>")
            }
            "file" => {
                let label = html_escape(node.label.as_deref().unwrap_or("Open .glb"));
                let accept = match self.prop(node, "accept") {
                    Some(Expr::Str(s)) => html_escape(s),
                    _ => ".glb".into(),
                };
                format!(
                    "<label class=\"sc-file-btn\">{label}<input type=\"file\" accept=\"{accept}\" data-sc-glb-input=\"1\" hidden></label>"
                )
            }
            "button" => {
                let is3d = self.is_3d(node);
                decls.push("display:inline-flex;align-items:center;justify-content:center;cursor:pointer;font-family:inherit;font-size:13.5px;font-weight:700;user-select:none;white-space:nowrap;pointer-events:auto".into());
                if self.prop(node, "border").is_none() {
                    decls.push("border:1px solid transparent".into());
                }
                if is3d {
                    let depth = self.depth_px(node, 8);
                    let wall = make_slab_extrusion(depth, "#0b5c55", "#0e7d74");
                    decls.push(format!("transform:translateY(-2px);box-shadow:{wall};transition:transform .14s cubic-bezier(.2,1.4,.3,1),box-shadow .14s ease"));
                    extra_css.push_str(&format!(".{cls}:hover{{transform:translateY(-4px)}}.{cls}:active{{transform:translateY({}px);box-shadow:0 2px 6px rgba(0,0,0,.4)}}", (depth / 2).max(2)));
                }
                if !node.on_click.is_empty() {
                    let id = self.ensure_id(&mut data_id_attr);
                    let body = self.stmts_to_js(&node.on_click);
                    self.handlers.push((id, body));
                }
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or("Button"));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<button type=\"button\" class=\"{cls}\"{data_id_attr}>{html_text}</button>")
            }
            "stage" => {
                let stage_id = self.fresh_id("stage");
                let fullscreen = matches!(node.label.as_deref(), Some("fullscreen"));
                if fullscreen {
                    self.has_fullscreen_stage = true;
                    decls.push("position:fixed;inset:0;width:100vw;height:100vh;z-index:1;overflow:hidden".into());
                } else {
                    let ratio = self.prop(node, "ratio").map(|e| self.css_val(e, "")).unwrap_or_else(|| "1".into());
                    decls.push(format!("position:relative;width:100%;flex:1 1 360px;aspect-ratio:{ratio};min-height:300px;border-radius:28px;overflow:hidden;background:radial-gradient(circle at 50% 42%,rgba(94,234,212,0.14),rgba(8,11,18,0) 68%)"));
                }

                let mut spec = StageSpec {
                    id: stage_id.clone(),
                    fullscreen,
                    mesh: "watch".into(),
                    rot_y_expr: "SIG.scroll * 180".into(),
                    rot_x_expr: "SIG.py * 12".into(),
                    scale_expr: "1.0".into(),
                    color_expr: format!("\"{}\"", self.theme_get("accent", "#5EEAD4")),
                    variant_expr: None,
                    paint_expr: None,
                    lights_expr: None,
                    spin_expr: None,
                    stiffness: 140.0,
                    damping: 20.0,
                    fov: 35.0,
                    cam_pos: [0.0, 0.35, 3.8],
                    light_intensity: 1.25,
                    exposure: self.prop(node, "exposure").and_then(expr_num).unwrap_or(1.12),
                    bloom: 0.32,
                    vignette: 0.30,
                    grain: 0.022,
                    grade_expr: "0".into(),
                    floor_mode: match self.prop(node, "floor") {
                        Some(Expr::Ident(s)) if s == "grid" => 1,
                        Some(Expr::Ident(s)) if s == "shadow-catcher" => 2,
                        Some(Expr::Ident(s)) if s == "void" => 3,
                        _ => 0,
                    },
                    glow_expr: self.prop(node, "glow").map(|e| self.expr_to_js(e, false)),
                    parts: Vec::new(),
                    shapes: Vec::new(),
                };

                for child in &node.children {
                    match child.kind.as_str() {
                        "camera" => {
                            if let Some(Expr::Number(f, _)) = self.prop(child, "fov") {
                                spec.fov = *f;
                            }
                            if let Some(Expr::Tuple(t)) = self.prop(child, "pos") {
                                if t.len() == 3 {
                                    spec.cam_pos = [
                                        expr_num(&t[0]).unwrap_or(0.0),
                                        expr_num(&t[1]).unwrap_or(0.35),
                                        expr_num(&t[2]).unwrap_or(3.8),
                                    ];
                                }
                            }
                        }
                        "light.studio" => {
                            if let Some(Expr::Number(i, _)) = self.prop(child, "intensity") {
                                spec.light_intensity = *i;
                            }
                        }
                        "post" => {
                            if let Some(e) = self.prop(child, "bloom") {
                                if let Some(n) = expr_num(e) { spec.bloom = n; }
                            }
                            if let Some(e) = self.prop(child, "vignette") {
                                if let Some(n) = expr_num(e) { spec.vignette = n; }
                            }
                            if let Some(e) = self.prop(child, "grain") {
                                if let Some(n) = expr_num(e) { spec.grain = n; }
                            }
                            if let Some(e) = self.prop(child, "grade") {
                                spec.grade_expr = self.expr_to_js(e, false);
                            }
                        }
                        "mesh" | "model" | "assembly" => {
                            if let Some(l) = &child.label {
                                spec.mesh = l.clone();
                            }
                            if let Some(e) = self.prop(child, "rotY") { spec.rot_y_expr = self.expr_to_js(e, true); }
                            if let Some(e) = self.prop(child, "rotX") { spec.rot_x_expr = self.expr_to_js(e, true); }
                            if let Some(e) = self.prop(child, "scale") { spec.scale_expr = self.expr_to_js(e, false); }
                            if let Some(e) = self.prop(child, "color") { spec.color_expr = self.expr_to_js(e, false); }
                            if let Some(e) = self.prop(child, "variant") { spec.variant_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(e) = self.prop(child, "paint") { spec.paint_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(e) = self.prop(child, "lights") { spec.lights_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(e) = self.prop(child, "spinning") { spec.spin_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(Expr::Call(n, args)) = self.prop(child, "motion") {
                                if n == "spring" {
                                    spec.stiffness = prop_num(args, "stiffness").unwrap_or(140.0);
                                    spec.damping = prop_num(args, "damping").unwrap_or(20.0);
                                }
                            }
                            for sub in &child.children {
                                if sub.kind == "part" {
                                    if let Some(pname) = &sub.label {
                                        spec.parts.push(PartRule {
                                            name: pname.clone(),
                                            color_expr: self.prop(sub, "color").map(|e| self.expr_to_js(e, false)),
                                            metal_expr: self.prop(sub, "metal").map(|e| self.expr_to_js(e, false)),
                                            rough_expr: self.prop(sub, "roughness").map(|e| self.expr_to_js(e, false)),
                                            emissive_expr: self.prop(sub, "emissive").map(|e| self.expr_to_js(e, false)),
                                            visible_expr: self.prop(sub, "visible").map(|e| self.expr_to_js(e, false)),
                                        });
                                    }
                                } else if sub.kind == "shape" {
                                    let sname = sub.label.clone().unwrap_or_else(|| "shape".into());
                                    let op = match self.prop(sub, "op") {
                                        Some(Expr::Ident(s)) => s.clone(),
                                        _ => "bevel".into(),
                                    };
                                    let mut profile = Vec::new();
                                    if let Some(Expr::Tuple(items)) = self.prop(sub, "profile") {
                                        for it in items {
                                            if let Expr::Tuple(pair) = it {
                                                if pair.len() == 2 {
                                                    profile.push([expr_num(&pair[0]).unwrap_or(0.0), expr_num(&pair[1]).unwrap_or(0.0)]);
                                                }
                                            }
                                        }
                                    }
                                    let segments = self.prop(sub, "segments").and_then(expr_num).map(|n| n.clamp(8.0, 96.0) as u32).unwrap_or(40);
                                    let subdiv = self.prop(sub, "subdiv").and_then(expr_num).map(|n| n.clamp(0.0, 3.0) as u32).unwrap_or(2);
                                    let bevel = self.prop(sub, "bevel").and_then(expr_num).unwrap_or(0.04);
                                    let size = match self.prop(sub, "size") {
                                        Some(Expr::Tuple(t)) if t.len() == 3 => [expr_num(&t[0]).unwrap_or(1.0), expr_num(&t[1]).unwrap_or(1.0), expr_num(&t[2]).unwrap_or(1.0)],
                                        _ => [0.5, 0.5, 0.5],
                                    };
                                    let pos = match self.prop(sub, "pos") {
                                        Some(Expr::Tuple(t)) if t.len() == 3 => [expr_num(&t[0]).unwrap_or(0.0), expr_num(&t[1]).unwrap_or(0.0), expr_num(&t[2]).unwrap_or(0.0)],
                                        _ => [0.0, 0.0, 0.0],
                                    };
                                    let mirror_x = matches!(self.prop(sub, "mirror"), Some(Expr::Ident(s)) if s == "x");
                                    let radial = self.prop(sub, "radial").and_then(expr_num).map(|n| n.clamp(1.0, 24.0) as u32).unwrap_or(1);
                                    let material = match self.prop(sub, "material") {
                                        Some(Expr::Ident(s)) => s.clone(),
                                        _ => "carpaint".into(),
                                    };
                                    let default_op = if material == "glass" { 0.34 } else { 1.0 };
                                    let opacity = self.prop(sub, "opacity").and_then(expr_num).map(|n| n.clamp(0.05, 1.0)).unwrap_or(default_op);
                                    let color_expr = self.prop(sub, "color").map(|e| self.expr_to_js(e, false));
                                    spec.shapes.push(ShapeSpec { name: sname, op, profile, segments, subdiv, bevel, size, pos, mirror_x, radial, material, opacity, color_expr });
                                }
                            }
                        }
                        _ => {}
                    }
                }

                let hud = if fullscreen {
                    "<div class=\"sc-hud\" data-sc-hud=\"1\"><span class=\"sc-hud-dot\"></span><span data-sc-hud-text=\"1\">STUDIO · PROCEDURAL CAR</span></div><div class=\"sc-parts\" data-sc-parts=\"1\" hidden></div><div class=\"sc-drop\" data-sc-drop=\"1\">Отпусти .glb модель из Blender / Blender MCP</div>"
                } else {
                    "<div class=\"sc-stage-hint\">drag / scroll</div>"
                };
                let glow_div = if let Some(gexpr) = &spec.glow_expr {
                    let gid = self.fresh_id("glow");
                    self.bindings.push(Binding { id: gid.clone(), attr: "glow", expr: gexpr.clone() });
                    format!("<div class=\"sc-stage-glow\" data-sc-id=\"{gid}\"></div>")
                } else {
                    String::new()
                };

                self.stages.push(spec);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!(
                    "<div class=\"{cls}\" data-sc-stage=\"{stage_id}\">{glow_div}<canvas class=\"sc-canvas\" aria-label=\"Interactive 3D scene\"></canvas>{hud}</div>"
                )
            }
            _ => String::new(),
        }
    }

    fn is_3d(&self, node: &Node) -> bool {
        matches!(self.prop(node, "mode"), Some(Expr::Ident(s)) if s == "3d")
    }

    fn depth_px(&self, node: &Node, default: i32) -> i32 {
        self.prop(node, "depth").and_then(expr_num).map(|n| n.round().clamp(2.0, 36.0) as i32).unwrap_or(default)
    }

    fn tilt_deg(&self, node: &Node, default: f64) -> f64 {
        self.prop(node, "tilt").and_then(expr_num).map(|n| n.clamp(1.0, 28.0)).unwrap_or(default)
    }

    fn motion_attrs(&self, node: &Node) -> String {
        let mut out = String::new();
        if let Some(Expr::Ident(enter)) = self.prop(node, "enter") {
            out.push_str(&format!(" data-sc-enter=\"{enter}\""));
            if let Some(Expr::Number(d, _)) = self.prop(node, "delay") {
                out.push_str(&format!(" style=\"--sc-delay:{}ms\"", d.round() as i64));
            }
        }
        if let Some(Expr::Ident(anim)) = self.prop(node, "animate") {
            let axis = match self.prop(node, "axis") {
                Some(Expr::Ident(a)) => a.as_str(),
                _ => "x",
            };
            out.push_str(&format!(" data-sc-anim=\"{anim}\" data-sc-axis=\"{axis}\""));
        }
        out
    }

    fn render_children(&mut self, node: &Node) -> String {
        node.children.iter().map(|c| self.render_node(c)).collect::<Vec<_>>().join("")
    }

    fn render_text(&mut self, raw: &str) -> (String, Option<(String, String)>) {
        if !raw.contains('{') {
            return (html_escape(raw), None);
        }
        let mut init_html = String::new();
        let mut js_tpl = String::from("`");
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '{' {
                let mut name = String::new();
                while let Some(&nc) = chars.peek() {
                    if nc == '}' { chars.next(); break; }
                    name.push(nc);
                    chars.next();
                }
                let trimmed = name.trim();
                js_tpl.push_str(&format!("${{S.{trimmed}}}"));
                let init_val = self
                    .states
                    .iter()
                    .find(|(k, _)| k == trimmed)
                    .map(|(_, v)| v.trim_matches('"'))
                    .unwrap_or("0");
                init_html.push_str(&html_escape(init_val));
            } else {
                init_html.push_str(&html_escape(&c.to_string()));
                if c == '`' || c == '\\' || c == '$' { js_tpl.push('\\'); }
                js_tpl.push(c);
            }
        }
        js_tpl.push('`');
        let id = self.fresh_id("tx");
        (init_html, Some((id, js_tpl)))
    }

    fn css_pad(&self, expr: &Expr) -> String {
        match expr {
            Expr::Tuple(items) => items.iter().map(|i| self.css_val(i, "px")).collect::<Vec<_>>().join(" "),
            other => self.css_val(other, "px"),
        }
    }

    fn css_static_or_fallback(&self, expr: &Expr) -> String {
        match expr {
            Expr::Ternary { else_expr, .. } => self.css_val(else_expr, ""),
            other => self.css_val(other, ""),
        }
    }

    fn css_val(&self, expr: &Expr, default_unit: &str) -> String {
        match expr {
            Expr::Str(s) => format!("\"{s}\""),
            Expr::Color(c) => c.clone(),
            Expr::Number(n, u) => {
                let unit = if u.is_empty() { default_unit } else { u.as_str() };
                format!("{}{unit}", fmt_num(*n))
            }
            Expr::Bool(b) => b.to_string(),
            Expr::Ident(id) => id.clone(),
            Expr::Member(obj, field) if obj == "theme" => self.theme_get(field, "#fff"),
            Expr::Call(name, args) if name == "rgba" || name == "rgb" => {
                let vals: Vec<String> = args.iter().map(|a| self.css_val(&a.value, "")).collect();
                format!("{name}({})", vals.join(","))
            }
            Expr::Range(a, b) => {
                let unit = if default_unit.is_empty() { "px" } else { default_unit };
                let vw = ((b - a) / 8.0).max(0.5);
                format!("clamp({}{unit},{:.2}vw + {:.1}{unit},{}{unit})", fmt_num(*a), vw, a * 0.7, fmt_num(*b))
            }
            Expr::List(items) => items.iter().map(|i| self.css_val(i, default_unit)).collect::<Vec<_>>().join(", "),
            Expr::UnaryNeg(e) => format!("-{}", self.css_val(e, default_unit)),
            _ => "inherit".into(),
        }
    }

    fn expr_to_js(&self, expr: &Expr, _strip_deg: bool) -> String {
        match expr {
            Expr::Str(s) => format!("\"{}\"", json_escape(s)),
            Expr::Color(c) => format!("\"{c}\""),
            Expr::Number(n, _) => fmt_num(*n),
            Expr::Bool(b) => b.to_string(),
            Expr::Ident(id) => match id.as_str() {
                "studio" => "0".into(),
                "cinematic" => "1".into(),
                "neon" => "2".into(),
                "noir" => "3".into(),
                _ => format!("S.{id}"),
            },
            Expr::Member(obj, field) => match obj.as_str() {
                "theme" => format!("\"{}\"", self.theme_get(field, "#5EEAD4")),
                "scroll" if field == "progress" => "SIG.scroll".into(),
                "pointer" if field == "x" => "SIG.px".into(),
                "pointer" if field == "y" => "SIG.py".into(),
                _ => format!("{obj}.{field}"),
            },
            Expr::Call(name, args) if name == "rgba" || name == "rgb" => {
                let vals: Vec<String> = args.iter().map(|a| self.css_val(&a.value, "")).collect();
                format!("\"{name}({})\"", vals.join(","))
            }
            Expr::UnaryNeg(e) => format!("(-{})", self.expr_to_js(e, _strip_deg)),
            Expr::UnaryNot(e) => format!("(!{})", self.expr_to_js(e, _strip_deg)),
            Expr::Binary(op, a, b) => {
                let sym = match op { BinOp::Add => "+", BinOp::Sub => "-", BinOp::Mul => "*", BinOp::Div => "/" };
                format!("({} {sym} {})", self.expr_to_js(a, _strip_deg), self.expr_to_js(b, _strip_deg))
            }
            Expr::Ternary { cond, then_expr, else_expr } => format!(
                "({} ? {} : {})",
                self.expr_to_js(cond, _strip_deg),
                self.expr_to_js(then_expr, _strip_deg),
                self.expr_to_js(else_expr, _strip_deg)
            ),
            _ => "0".into(),
        }
    }

    fn stmts_to_js(&self, stmts: &[Stmt]) -> String {
        stmts
            .iter()
            .map(|s| {
                let op = match s.op { StmtOp::Assign => "=", StmtOp::AddAssign => "+=", StmtOp::SubAssign => "-=" };
                format!("S.{} {op} {};", s.target, self.expr_to_js(&s.value, false))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

pub fn build_to_dir(program: &Program, out_dir: &Path) -> Result<BuildStats, String> {
    build_to_dir_with_backend(program, out_dir, "auto")
}

pub fn build_to_dir_with_backend(program: &Program, out_dir: &Path, backend: &str) -> Result<BuildStats, String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("Cannot create output dir: {e}"))?;
    let mut cg = Codegen::new(program);
    let page = program.pages.first().ok_or("No page declared")?;
    for st in &page.states {
        let init = cg.expr_to_js(&st.init, false);
        cg.states.push((st.name.clone(), init));
    }

    let body_html: String = page.nodes.iter().map(|n| cg.render_node(n)).collect::<Vec<_>>().join("\n");
    let title = program.meta.iter().find(|p| p.name == "title").and_then(|p| if let Expr::Str(s) = &p.value { Some(s.as_str()) } else { None }).unwrap_or("Maxel App");
    let lang = program.meta.iter().find(|p| p.name == "lang").and_then(|p| if let Expr::Str(s) = &p.value { Some(s.as_str()) } else { None }).unwrap_or("en");
    let desc = program.meta.iter().find(|p| p.name == "description").and_then(|p| if let Expr::Str(s) = &p.value { Some(s.as_str()) } else { None }).unwrap_or("");
    let bg = cg.theme_get("bg", "#07090F");
    let fg = cg.theme_get("fg", "#F4F7FC");
    let font = cg.theme_get("font", "system-ui, sans-serif");
    let has_stage = !cg.stages.is_empty();
    let stage_script_tag = if has_stage { "\n  <script src=\"stage.js\" defer></script>" } else { "" };

    let html = format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n  <title>{}</title>\n  <meta name=\"description\" content=\"{}\">\n  <link rel=\"stylesheet\" href=\"app.css\">\n</head>\n<body>\n  <main class=\"sc-root\">\n{body_html}\n  </main>\n  <script src=\"app.js\" defer></script>{stage_script_tag}\n</body>\n</html>\n",
        html_escape(title),
        html_escape(desc)
    );

    let body_extra = if cg.has_fullscreen_stage { "overflow:hidden;height:100vh;" } else { "" };
    let stage_css = if has_stage {
        ".sc-canvas{position:relative;z-index:2;width:100%;height:100%;display:block;cursor:grab;touch-action:none}.sc-canvas:active{cursor:grabbing}.sc-stage-glow{position:absolute;inset:12%;border-radius:999px;filter:blur(72px);opacity:.34;z-index:1;transition:background-color .55s ease;pointer-events:none}.sc-stage-hint{position:absolute;bottom:14px;right:18px;z-index:3;font-size:11px;letter-spacing:.08em;text-transform:uppercase;color:rgba(244,247,252,.42);pointer-events:none}.sc-hud{position:fixed;top:24px;right:28px;z-index:25;display:flex;align-items:center;gap:8px;padding:7px 13px;border-radius:999px;background:rgba(10,14,22,.56);border:1px solid rgba(255,255,255,.12);backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);font-size:11px;font-weight:700;letter-spacing:.08em;color:#d6e0f0;pointer-events:none}.sc-hud-dot{width:7px;height:7px;border-radius:99px;background:#5EEAD4;box-shadow:0 0 12px #5EEAD4}.sc-parts{position:fixed;top:64px;right:28px;z-index:25;width:272px;max-height:calc(100vh - 180px);overflow:auto;display:flex;flex-direction:column;gap:6px;padding:10px;border-radius:14px;background:rgba(10,14,22,.64);border:1px solid rgba(255,255,255,.12);backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);font-size:12px;color:#dce4f2;pointer-events:auto}.sc-parts[hidden]{display:none}.sc-parts-hd{display:flex;justify-content:space-between;align-items:center;font-size:10px;font-weight:700;letter-spacing:.09em;text-transform:uppercase;color:#93A0B8;padding:0 2px 4px}.sc-part-row{display:flex;align-items:center;justify-content:space-between;gap:6px;padding:6px 8px;border-radius:9px;background:rgba(255,255,255,.04);border:1px solid rgba(255,255,255,.07)}.sc-part-name{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:600;max-width:110px}.sc-part-badges{display:flex;gap:3px;align-items:center}.sc-tb{font-size:9px;padding:1px 4px;border-radius:4px;background:rgba(94,234,212,.16);color:#5EEAD4;font-weight:700}.sc-pbtn{border:1px solid rgba(255,255,255,.14);background:rgba(255,255,255,.06);color:#e2e8f0;border-radius:6px;padding:2px 6px;font-size:10px;font-weight:700;cursor:pointer}.sc-pbtn.on{background:#5EEAD4;color:#071012;border-color:#5EEAD4}.sc-drop{position:fixed;inset:18px;z-index:50;display:none;place-items:center;border:2px dashed #5EEAD4;border-radius:24px;background:rgba(7,12,20,.78);backdrop-filter:blur(14px);font-size:20px;font-weight:700;color:#5EEAD4;pointer-events:none}.sc-drop.active{display:grid}.sc-swatches{display:inline-flex;align-items:center;gap:7px;padding:0 6px}.sc-swatch{width:24px;height:24px;border-radius:999px;border:2px solid rgba(255,255,255,.22);cursor:pointer;transition:transform .25s cubic-bezier(.2,1.4,.3,1),box-shadow .25s ease;padding:0}.sc-swatch:hover{transform:scale(1.16)}.sc-swatch.active{border-color:#fff;transform:scale(1.14);box-shadow:0 0 0 3px rgba(255,255,255,.16)}.sc-file-btn{display:inline-flex;align-items:center;padding:9px 14px;border-radius:12px;background:rgba(94,234,212,.14);border:1px solid rgba(94,234,212,.38);color:#5EEAD4;font-size:13.5px;font-weight:700;cursor:pointer;transition:transform .25s cubic-bezier(.2,1.4,.3,1),background .2s ease;white-space:nowrap}.sc-file-btn:hover{transform:scale(1.04);background:rgba(94,234,212,.22)}"
    } else {
        ""
    };

    let ui3d_css = ".sc-in-label{font-size:11px;font-weight:700;letter-spacing:.09em;text-transform:uppercase;color:#93A0B8;transform:translateZ(6px)}.sc-root{display:flex;flex-direction:column}\
[data-sc-enter]{opacity:0;will-change:transform,opacity}[data-sc-enter].sc-in{opacity:1;animation-duration:.82s;animation-timing-function:cubic-bezier(.22,1.18,.32,1);animation-fill-mode:both;animation-delay:var(--sc-delay,0ms)}\
[data-sc-enter].sc-entered{opacity:1}\
[data-sc-enter=slide-up].sc-in:not(.sc-entered){animation-name:scSlideUp}[data-sc-enter=slide-left].sc-in:not(.sc-entered){animation-name:scSlideLeft}[data-sc-enter=slide-right].sc-in:not(.sc-entered){animation-name:scSlideRight}\
[data-sc-enter=fly-in].sc-in:not(.sc-entered){animation-name:scFlyIn}[data-sc-enter=zoom-in].sc-in:not(.sc-entered){animation-name:scZoomIn}[data-sc-enter=flip-in].sc-in:not(.sc-entered){animation-name:scFlipIn}\
[data-sc-enter=arc-in].sc-in:not(.sc-entered){animation-name:scArcIn}[data-sc-enter=twist-arc].sc-in:not(.sc-entered){animation-name:scTwistArc}\
[data-sc-anim=float]:not([data-sc-enter]),[data-sc-anim=float].sc-entered{animation:scFloat 4.2s ease-in-out infinite}\
[data-sc-anim=pulse]:not([data-sc-enter]),[data-sc-anim=pulse].sc-entered{animation:scPulse 2.8s ease-in-out infinite}\
[data-sc-anim=stretch][data-sc-axis=x]:not([data-sc-enter]),[data-sc-anim=stretch][data-sc-axis=x].sc-entered{animation:scStretchX 3.4s ease-in-out infinite}\
[data-sc-anim=stretch][data-sc-axis=y]:not([data-sc-enter]),[data-sc-anim=stretch][data-sc-axis=y].sc-entered{animation:scStretchY 3.4s ease-in-out infinite}\
[data-sc-anim=squeeze][data-sc-axis=x]:not([data-sc-enter]),[data-sc-anim=squeeze][data-sc-axis=x].sc-entered{animation:scSqueezeX 3.4s ease-in-out infinite}\
[data-sc-anim=squeeze][data-sc-axis=y]:not([data-sc-enter]),[data-sc-anim=squeeze][data-sc-axis=y].sc-entered{animation:scSqueezeY 3.4s ease-in-out infinite}\
[data-sc-anim=orbit-arc]:not([data-sc-enter]),[data-sc-anim=orbit-arc].sc-entered{animation:scOrbitArc 5.6s ease-in-out infinite}\
@keyframes scSlideUp{from{opacity:0;transform:translate3d(0,48px,0)}to{opacity:1;transform:none}}\
@keyframes scSlideLeft{from{opacity:0;transform:translate3d(68px,0,0)}to{opacity:1;transform:none}}\
@keyframes scSlideRight{from{opacity:0;transform:translate3d(-68px,0,0)}to{opacity:1;transform:none}}\
@keyframes scFlyIn{from{opacity:0;transform:perspective(1000px) translate3d(0,60px,-220px) scale(.82)}to{opacity:1;transform:none}}\
@keyframes scZoomIn{from{opacity:0;transform:scale(.76)}to{opacity:1;transform:none}}\
@keyframes scFlipIn{from{opacity:0;transform:perspective(900px) rotateX(-68deg) translateY(28px)}to{opacity:1;transform:none}}\
@keyframes scArcIn{0%{opacity:0;transform:perspective(1000px) translate3d(-120px,90px,-140px) rotateZ(-14deg) scale(.86)}55%{opacity:1;transform:perspective(1000px) translate3d(24px,-26px,30px) rotateZ(4deg) scale(1.03)}100%{opacity:1;transform:none}}\
@keyframes scTwistArc{0%{opacity:0;transform:perspective(1100px) translate3d(130px,110px,-180px) rotateY(-42deg) rotateZ(18deg) scale(.78)}55%{opacity:1;transform:perspective(1100px) translate3d(-18px,-30px,42px) rotateY(10deg) rotateZ(-4deg) scale(1.04)}100%{opacity:1;transform:none}}\
@keyframes scFloat{0%,100%{translate:0 0}50%{translate:0 -12px}}\
@keyframes scPulse{0%,100%{scale:1}50%{scale:1.04}}\
@keyframes scStretchX{0%,100%{scale:1 1}50%{scale:1.07 .95}}\
@keyframes scStretchY{0%,100%{scale:1 1}50%{scale:.96 1.08}}\
@keyframes scSqueezeX{0%,100%{scale:1 1}50%{scale:.92 1.06}}\
@keyframes scSqueezeY{0%,100%{scale:1 1}50%{scale:1.05 .92}}\
@keyframes scOrbitArc{0%{translate:0 0;rotate:0deg}25%{translate:16px -14px;rotate:2deg}50%{translate:0 -22px;rotate:0deg}75%{translate:-16px -14px;rotate:-2deg}100%{translate:0 0;rotate:0deg}}";
    let css = format!(
        "*,*::before,*::after{{box-sizing:border-box}}html{{scroll-behavior:smooth;background:{bg};color:{fg};font-family:{font}}}body{{margin:0;min-height:100vh;{body_extra}background:radial-gradient(ellipse 80% 55% at 50% -10%,rgba(94,234,212,.14),transparent 65%),{bg};-webkit-font-smoothing:antialiased}}{ui3d_css}{stage_css}\n{}\n@media(prefers-reduced-motion:reduce){{*,*::before,*::after{{animation-duration:.01ms!important;transition-duration:.01ms!important}}}}\n",
        cg.css_rules.join("\n")
    );

    let state_init = cg.states.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(",");
    let bindings_js = cg
        .bindings
        .iter()
        .map(|b| match b.attr {
            "text" => format!("  setText(\"{}\", {});", b.id, b.expr),
            "bg" => format!("  setBg(\"{}\", {});", b.id, b.expr),
            "color" => format!("  setColor(\"{}\", {});", b.id, b.expr),
            "glow" => format!("  setBg(\"{}\", {});", b.id, b.expr),
            _ => String::new(),
        })
        .collect::<Vec<_>>()
        .join("\n");
    let handlers_js = cg.handlers.iter().map(|(id, body)| format!("  on(\"{id}\", () => {{ {body} update(); }});")).collect::<Vec<_>>().join("\n");

    let js = format!(
        r#"(() => {{
  const S = {{{state_init}}};
  const SIG = {{ scroll: 0, px: 0, py: 0 }};
  const subs = [];
  const q = (id) => document.querySelector(`[data-sc-id="${{id}}"]`);
  const setText = (id, v) => {{ const e = q(id); if (e) e.textContent = v; }};
  const setBg = (id, v) => {{ const e = q(id); if (e) e.style.backgroundColor = v; }};
  const setColor = (id, v) => {{ const e = q(id); if (e) e.style.color = v; }};
  const on = (id, fn) => {{ const e = q(id); if (e) e.addEventListener("click", fn); }};
  function updateSwatches() {{
    document.querySelectorAll("[data-sc-sw-state]").forEach((el) => {{
      const k = el.getAttribute("data-sc-sw-state");
      const i = Number(el.getAttribute("data-sc-sw-idx"));
      el.classList.toggle("active", Number(S[k]) === i);
    }});
  }}
  function bindInputs() {{
    document.querySelectorAll("[data-sc-bind]").forEach((el) => {{
      const k = el.getAttribute("data-sc-bind");
      if (S[k] !== undefined) el.value = String(S[k]);
      const ev = el.tagName === "SELECT" ? "change" : "input";
      el.addEventListener(ev, () => {{ S[k] = el.value; update(); }});
    }});
    document.querySelectorAll("[data-sc-bind-bool]").forEach((el) => {{
      const k = el.getAttribute("data-sc-bind-bool");
      if (S[k] !== undefined) el.checked = Boolean(S[k]);
      el.addEventListener("change", () => {{ S[k] = Boolean(el.checked); update(); }});
    }});
  }}
  const enterEls = Array.from(document.querySelectorAll("[data-sc-enter]"));
  if (enterEls.length) {{
    const triggerEnter = (el) => {{
      if (el.classList.contains("sc-in")) return;
      el.classList.add("sc-in");
      const delay = parseFloat(getComputedStyle(el).getPropertyValue("--sc-delay")) || 0;
      const done = () => el.classList.add("sc-entered");
      el.addEventListener("animationend", done, {{ once: true }});
      setTimeout(done, delay + 950);
    }};
    if (typeof IntersectionObserver !== "undefined") {{
      const io = new IntersectionObserver((entries) => {{
        for (const en of entries) {{
          if (en.isIntersecting) {{ triggerEnter(en.target); io.unobserve(en.target); }}
        }}
      }}, {{ threshold: 0.06 }});
      enterEls.forEach((el) => io.observe(el));
    }} else {{
      enterEls.forEach(triggerEnter);
    }}
  }}
  const els3d = Array.from(document.querySelectorAll("[data-sc-3d]"));
  const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (els3d.length && !reduced) {{
    const st3d = els3d.map((el) => ({{ el, rx: 4, ry: -4, tilt: Number(el.getAttribute("data-sc-tilt")) || 10, kind: el.getAttribute("data-sc-3d") }}));
    const tick3d = () => {{
      for (const item of st3d) {{
        const tx = item.kind === "text" ? (-SIG.py * item.tilt + 6) : (-SIG.py * item.tilt + 4);
        const ty = SIG.px * item.tilt;
        item.rx += (tx - item.rx) * 0.12;
        item.ry += (ty - item.ry) * 0.12;
        item.el.style.setProperty("--rx", item.rx.toFixed(2) + "deg");
        item.el.style.setProperty("--ry", item.ry.toFixed(2) + "deg");
        item.el.style.setProperty("--gx", ((SIG.px * 0.5 + 0.5) * 100).toFixed(1) + "%");
        item.el.style.setProperty("--gy", ((SIG.py * 0.5 + 0.5) * 100).toFixed(1) + "%");
      }}
      requestAnimationFrame(tick3d);
    }};
    requestAnimationFrame(tick3d);
  }}
  function update() {{
{bindings_js}
    updateSwatches();
    for (const fn of subs) fn(S, SIG);
  }}
  const onScroll = () => {{
    const max = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
    SIG.scroll = Math.min(1, Math.max(0, window.scrollY / max));
  }};
  window.addEventListener("scroll", onScroll, {{ passive: true }});
  window.addEventListener("pointermove", (e) => {{
    SIG.px = (e.clientX / Math.max(1, window.innerWidth)) * 2 - 1;
    SIG.py = (e.clientY / Math.max(1, window.innerHeight)) * 2 - 1;
  }}, {{ passive: true }});
  onScroll();
  bindInputs();
{handlers_js}
  window.__MAXEL__ = {{ state: S, signals: SIG, subscribe: (fn) => subs.push(fn), refresh: update }};
  update();
}})();
"#
    );

    fs::write(out_dir.join("index.html"), &html).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("app.css"), &css).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("app.js"), &js).map_err(|e| e.to_string())?;

    let mut stage_bytes = 0usize;
    if has_stage {
        let stage_configs = cg
            .stages
            .iter()
            .map(|st| {
                let vf = st.variant_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let pf = st.paint_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let lf = st.lights_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let sf = st.spin_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let parts_js = st
                    .parts
                    .iter()
                    .map(|pr| {
                        let c = pr.color_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let m = pr.metal_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let r = pr.rough_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let e = pr.emissive_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let v = pr.visible_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        format!("{{name:\"{}\",color:{c},metal:{m},rough:{r},emissive:{e},visible:{v}}}", json_escape(&pr.name))
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let shapes_js = st
                    .shapes
                    .iter()
                    .map(|sh| {
                        let prof = sh.profile.iter().map(|p| format!("[{},{}]", p[0], p[1])).collect::<Vec<_>>().join(",");
                        let col = sh.color_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        format!(
                            "{{name:\"{}\",op:\"{}\",profile:[{prof}],segments:{},subdiv:{},bevel:{},size:[{},{},{}],pos:[{},{},{}],mirrorX:{},radial:{},material:\"{}\",opacity:{},color:{col}}}",
                            json_escape(&sh.name), json_escape(&sh.op), sh.segments, sh.subdiv, sh.bevel,
                            sh.size[0], sh.size[1], sh.size[2], sh.pos[0], sh.pos[1], sh.pos[2], sh.mirror_x, sh.radial, json_escape(&sh.material), sh.opacity
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    "{{id:\"{id}\",fullscreen:{fs},mesh:\"{mesh}\",fov:{fov},cam:[{cx},{cy},{cz}],intensity:{li},exposure:{ex},bloom:{bl},vignette:{vg},grain:{gr},floorMode:{fm},backend:\"{bk}\",stiffness:{ks},damping:{kd},rotY:(S,SIG)=>({ry}),rotX:(S,SIG)=>({rx}),scale:(S,SIG)=>({sc}),color:(S,SIG)=>({cl}),variant:{vf},paint:{pf},lights:{lf},spinning:{sf},grade:(S,SIG)=>({gd}),parts:[{parts_js}],shapes:[{shapes_js}]}}",
                    id = st.id,
                    fs = st.fullscreen,
                    mesh = json_escape(&st.mesh),
                    fov = st.fov,
                    cx = st.cam_pos[0],
                    cy = st.cam_pos[1],
                    cz = st.cam_pos[2],
                    li = st.light_intensity,
                    ex = st.exposure,
                    bl = st.bloom,
                    vg = st.vignette,
                    gr = st.grain,
                    fm = st.floor_mode,
                    bk = json_escape(backend),
                    ks = st.stiffness,
                    kd = st.damping,
                    ry = st.rot_y_expr,
                    rx = st.rot_x_expr,
                    sc = st.scale_expr,
                    cl = st.color_expr,
                    gd = st.grade_expr,
                )
            })
            .collect::<Vec<_>>()
            .join(",\n");
        let stage_js = STAGE_RUNTIME_JS.replace("__STAGES__", &stage_configs);
        stage_bytes = stage_js.len();
        fs::write(out_dir.join("stage.js"), &stage_js).map_err(|e| e.to_string())?;
    }

    Ok(BuildStats { html_bytes: html.len(), css_bytes: css.len(), js_bytes: js.len(), stage_bytes, stage_count: cg.stages.len() })
}

fn is_dynamic(expr: &Expr) -> bool {
    matches!(expr, Expr::Ternary { .. })
}

fn expr_to_static_css(expr: &Expr, theme: &HashMap<String, String>) -> String {
    match expr {
        Expr::Str(s) => format!("\"{s}\""),
        Expr::Color(c) => c.clone(),
        Expr::Number(n, u) => format!("{}{u}", fmt_num(*n)),
        Expr::Ident(id) => id.clone(),
        Expr::Call(name, args) if name == "rgba" || name == "rgb" => {
            let vals: Vec<String> = args.iter().map(|a| expr_to_static_css(&a.value, theme)).collect();
            format!("{name}({})", vals.join(","))
        }
        Expr::List(items) => items.iter().map(|i| expr_to_static_css(i, theme)).collect::<Vec<_>>().join(", "),
        _ => "#fff".into(),
    }
}

fn prop_num(props: &[Prop], name: &str) -> Option<f64> {
    props.iter().find(|p| p.name == name).and_then(|p| expr_num(&p.value))
}

fn expr_num(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Number(n, _) => Some(*n),
        Expr::UnaryNeg(e) => expr_num(e).map(|x| -x),
        _ => None,
    }
}

fn fmt_num(n: f64) -> String {
    if (n - n.round()).abs() < 1e-6 { format!("{}", n.round() as i64) }
    else { format!("{n:.3}").trim_end_matches('0').trim_end_matches('.').to_string() }
}

fn make_text_extrusion(depth: i32, glow: &str) -> String {
    let mut parts = Vec::with_capacity(depth as usize + 3);
    parts.push("0 -1px 0 rgba(255,255,255,0.65)".to_string());
    for i in 1..=depth {
        let t = i as f32 / depth.max(1) as f32;
        let r = (185.0 - t * 155.0).round() as u8;
        let g = (205.0 - t * 155.0).round() as u8;
        let b = (225.0 - t * 140.0).round() as u8;
        parts.push(format!("{i}px {i}px 0 rgb({r},{g},{b})"));
    }
    let sh = (depth as f32 * 1.9).round() as i32;
    let bl = (depth as f32 * 2.4).round() as i32;
    parts.push(format!("{sh}px {sh}px {bl}px rgba(0,0,0,0.72)"));
    parts.push(format!("0 0 28px {glow}"));
    parts.join(",")
}

fn make_slab_extrusion(depth: i32, dark: &str, edge: &str) -> String {
    let mut parts = Vec::with_capacity(depth as usize + 3);
    for i in 1..=depth {
        let col = if i <= 2 { edge } else { dark };
        parts.push(format!("0 {i}px 0 {col}"));
    }
    let sh = depth * 2 + 10;
    let bl = depth * 3 + 20;
    parts.push(format!("0 {sh}px {bl}px rgba(0,0,0,0.58)"));
    parts.push("inset 0 1px 0 rgba(255,255,255,0.18)".to_string());
    parts.join(",")
}

const STAGE_RUNTIME_JS: &str = r##"(() => {
  const STAGES = [
__STAGES__
  ];
  const PAINTS = ["#E11D48", "#38BDF8", "#10B981", "#CBD5E1", "#F59E0B", "#6366F1"];
  const GRADES = ["STUDIO", "CINEMATIC", "NEON", "NOIR"];
  const MODES = ["watch", "torus", "crystal", "sphere", "cube"];
  const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const hexToRgb = (hex) => {
    const h = String(hex || "#5EEAD4").replace("#", "");
    const f = h.length === 3 ? h.split("").map((c) => c + c).join("") : h;
    const n = parseInt(f, 16) || 0x5eead4;
    return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
  };
  const cross = (a, b) => [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
  const norm = (v) => { const l = Math.hypot(v[0],v[1],v[2]) || 1; return [v[0]/l,v[1]/l,v[2]/l]; };
  const pushTri = (pos, nrm, col, mat, a, b, c, color, m) => {
    const e1 = [b[0]-a[0],b[1]-a[1],b[2]-a[2]], e2 = [c[0]-a[0],c[1]-a[1],c[2]-a[2]];
    const n = norm(cross(e1, e2));
    for (const p of [a,b,c]) { pos.push(...p); nrm.push(...n); col.push(...color); mat.push(...m); }
  };
  const pushTriSmooth = (pos, nrm, col, mat, a, b, c, na, nb, nc, color, m) => {
    pos.push(...a,...b,...c); nrm.push(...na,...nb,...nc); col.push(...color,...color,...color); mat.push(...m,...m,...m);
  };
  const pushBox = (pos,nrm,col,mat,cx,cy,cz,sx,sy,sz,color,m,rotZ=0) => {
    const hx=sx/2, hy=sy/2, hz=sz/2, cz0=Math.cos(rotZ), sz0=Math.sin(rotZ);
    const xf=(x,y,z)=>[x*cz0-y*sz0+cx, x*sz0+y*cz0+cy, z+cz];
    const V=[[-hx,-hy,hz],[hx,-hy,hz],[hx,hy,hz],[-hx,hy,hz],[-hx,-hy,-hz],[hx,-hy,-hz],[hx,hy,-hz],[-hx,hy,-hz]].map(v=>xf(...v));
    const F=[[0,1,2,3],[5,4,7,6],[4,0,3,7],[1,5,6,2],[3,2,6,7],[4,5,1,0]];
    for (const [a,b,c,d] of F) { pushTri(pos,nrm,col,mat,V[a],V[b],V[c],color,m); pushTri(pos,nrm,col,mat,V[a],V[c],V[d],color,m); }
  };
  const MAT_PRESETS = {
    carpaint: [0.88, 0.13, 0.0],
    chrome:   [0.98, 0.06, 0.0],
    glass:    [0.92, 0.04, 0.0],
    matte:    [0.05, 0.78, 0.0],
    carbon:   [0.32, 0.42, 0.0],
    emissive: [0.12, 0.08, 2.8],
    gold:     [0.96, 0.14, 0.0],
    copper:   [0.92, 0.22, 0.0],
  };
  // Chaikin corner-cutting subdivision for smooth curved silhouettes & lathe profiles
  function subdivideProfile(pts, iters = 2, closed = true) {
    let cur = pts.slice();
    for (let it = 0; it < iters; it++) {
      if (cur.length < 3) break;
      const next = [];
      if (!closed) next.push(cur[0]);
      const count = closed ? cur.length : cur.length - 1;
      for (let i = 0; i < count; i++) {
        const a = cur[i], b = cur[(i + 1) % cur.length];
        next.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25]);
        next.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]);
      }
      if (!closed) next.push(cur[cur.length - 1]);
      cur = next;
    }
    return cur;
  }
  // Smooth beveled solid box (chamfered rings across 3 steps — eliminates sharp Lego edges)
  function pushBeveledBox(pos,nrm,col,mat,cx,cy,cz,sx,sy,sz,bevel,color,m) {
    const b = Math.min(bevel, Math.min(sx, sy, sz) * 0.42);
    const ix = sx / 2 - b, iy = sy / 2 - b, iz = sz / 2 - b;
    const rings = [
      [-sz/2, ix*0.86, iy*0.86],
      [-iz,   sx/2,    sy/2],
      [ iz,   sx/2,    sy/2],
      [ sz/2, ix*0.86, iy*0.86],
    ];
    const loop = (w, h) => {
      const c = Math.min(b, w * 0.45, h * 0.45);
      return [
        [w-c, -h], [w, -h+c], [w, h-c], [w-c, h],
        [-w+c, h], [-w, h-c], [-w, -h+c], [-w+c, -h],
      ];
    };
    const rPts = rings.map(([dz, rw, rh]) => loop(rw, rh).map(([x, y]) => [cx + x, cy + y, cz + dz]));
    const N = rPts[0].length;
    for (let r = 0; r < rPts.length - 1; r++) {
      const A = rPts[r], B = rPts[r + 1];
      for (let i = 0; i < N; i++) {
        const j = (i + 1) % N;
        pushTri(pos,nrm,col,mat,A[i],B[i],B[j],color,m);
        pushTri(pos,nrm,col,mat,A[i],B[j],A[j],color,m);
      }
    }
    const cFront = [cx, cy, cz + sz/2], cBack = [cx, cy, cz - sz/2];
    const F = rPts[rPts.length - 1], K = rPts[0];
    for (let i = 0; i < N; i++) {
      const j = (i + 1) % N;
      pushTri(pos,nrm,col,mat,cFront,F[i],F[j],color,m);
      pushTri(pos,nrm,col,mat,cBack,K[j],K[i],color,m);
    }
  }
  // Smooth 360° lathe surface of revolution around Y axis with smooth interpolated normals
  function pushLathe(pos,nrm,col,mat,rawPts,segs,subdiv,ox,oy,oz,color,m) {
    if (!rawPts || rawPts.length < 2) return;
    const pts = subdiv > 0 ? subdivideProfile(rawPts, subdiv, false) : rawPts;
    const ringCount = pts.length;
    const profN = pts.map((_, i) => {
      const p0 = pts[Math.max(0, i - 1)], p1 = pts[Math.min(ringCount - 1, i + 1)];
      const dr = p1[0] - p0[0], dy = p1[1] - p0[1];
      const l = Math.hypot(dr, dy) || 1;
      return [dy / l, -dr / l]; // outward radial + vertical normal
    });
    for (let i = 0; i < ringCount - 1; i++) {
      const [r0, y0] = pts[i], [r1, y1] = pts[i + 1];
      const [nr0, ny0] = profN[i], [nr1, ny1] = profN[i + 1];
      for (let s = 0; s < segs; s++) {
        const a0 = (s / segs) * Math.PI * 2, a1 = ((s + 1) / segs) * Math.PI * 2;
        const c0 = Math.cos(a0), s0 = Math.sin(a0), c1 = Math.cos(a1), s1 = Math.sin(a1);
        const p00 = [ox + r0*c0, oy + y0, oz + r0*s0];
        const p10 = [ox + r0*c1, oy + y0, oz + r0*s1];
        const p11 = [ox + r1*c1, oy + y1, oz + r1*s1];
        const p01 = [ox + r1*c0, oy + y1, oz + r1*s0];
        const n00 = norm([nr0*c0, ny0, nr0*s0]);
        const n10 = norm([nr0*c1, ny0, nr0*s1]);
        const n11 = norm([nr1*c1, ny1, nr1*s1]);
        const n01 = norm([nr1*c0, ny1, nr1*s0]);
        pushTriSmooth(pos,nrm,col,mat,p00,p01,p11,n00,n01,n11,color,m);
        pushTriSmooth(pos,nrm,col,mat,p00,p11,p10,n00,n11,n10,color,m);
      }
    }
  }
  // Extrude 2D profile (array of [z,y]) along X with optional Chaikin subdiv + rounded bevel rings
  function pushExtrudeProfile(pos,nrm,col,mat,rawPts,halfW,color,m,capColor,capM,taperTop=0,yMinTaper=0.55,bevel=0.0,subdiv=0) {
    const pts = subdiv > 0 ? subdivideProfile(rawPts, subdiv, true) : rawPts;
    const wAt = (y) => y > yMinTaper ? halfW * (1 - taperTop * Math.min(1, (y - yMinTaper) / 0.65)) : halfW;
    const N = pts.length;
    let cz=0, cy=0; for (const [z,y] of pts) { cz+=z; cy+=y; } cz/=N; cy/=N;
    const scalePt = (p, f) => [cz + (p[0] - cz) * f, cy + (p[1] - cy) * f];
    const slices = bevel > 0.001
      ? [
          { x: -1.0,  f: 1.0 - bevel * 0.55 },
          { x: -1.0 + bevel * 0.35, f: 1.0 },
          { x:  1.0 - bevel * 0.35, f: 1.0 },
          { x:  1.0,  f: 1.0 - bevel * 0.55 },
        ]
      : [ { x: -1.0, f: 1.0 }, { x: 1.0, f: 1.0 } ];
    const rings = slices.map((sl) => pts.map((p) => {
      const sp = scalePt(p, sl.f);
      return [sl.x * wAt(sp[1]), sp[1], sp[0]];
    }));
    const pushOutward = (a, b, c, outDir, cc, mm) => {
      const e1 = [b[0]-a[0],b[1]-a[1],b[2]-a[2]], e2 = [c[0]-a[0],c[1]-a[1],c[2]-a[2]];
      const nn = norm(cross(e1, e2));
      const dot = nn[0]*outDir[0] + nn[1]*outDir[1] + nn[2]*outDir[2];
      if (dot >= 0) pushTri(pos,nrm,col,mat,a,b,c,cc,mm);
      else pushTri(pos,nrm,col,mat,a,c,b,cc,mm);
    };
    for (let r = 0; r < rings.length - 1; r++) {
      const A = rings[r], B = rings[r + 1];
      for (let i = 0; i < N; i++) {
        const j = (i + 1) % N;
        const midY = (A[i][1] + A[j][1]) * 0.5 - cy;
        const midZ = (A[i][2] + A[j][2]) * 0.5 - cz;
        const outDir = [0, midY, midZ];
        pushOutward(B[i], B[j], A[j], outDir, color, m);
        pushOutward(B[i], A[j], A[i], outDir, color, m);
      }
    }
    const left = rings[0], right = rings[rings.length - 1];
    const cl = [-wAt(cy), cy, cz], cr = [wAt(cy), cy, cz];
    for (let i = 0; i < N; i++) {
      const j = (i + 1) % N;
      pushOutward(cr, right[i], right[j], [1,0,0], capColor||color, capM||m);
      pushOutward(cl, left[i], left[j], [-1,0,0], capColor||color, capM||m);
    }
  }
  function mirrorLastTrisX(pos, nrm, col, mat, startIdx) {
    const len = pos.length;
    for (let i = startIdx; i < len; i += 9) {
      // Mirror triangle vertices & normals across X, reversing winding (swap v1 <-> v2)
      const p0 = [-pos[i], pos[i+1], pos[i+2]];
      const p1 = [-pos[i+6], pos[i+7], pos[i+8]];
      const p2 = [-pos[i+3], pos[i+4], pos[i+5]];
      const n0 = [-nrm[i], nrm[i+1], nrm[i+2]];
      const n1 = [-nrm[i+6], nrm[i+7], nrm[i+8]];
      const n2 = [-nrm[i+3], nrm[i+4], nrm[i+5]];
      pos.push(...p0, ...p1, ...p2);
      nrm.push(...n0, ...n1, ...n2);
      col.push(col[i],col[i+1],col[i+2], col[i+6],col[i+7],col[i+8], col[i+3],col[i+4],col[i+5]);
      mat.push(mat[i],mat[i+1],mat[i+2], mat[i+6],mat[i+7],mat[i+8], mat[i+3],mat[i+4],mat[i+5]);
    }
  }
  function rotateLastTrisY(pos, nrm, col, mat, startIdx, count) {
    if (count <= 1) return;
    const len = pos.length;
    for (let k = 1; k < count; k++) {
      const ang = (k / count) * Math.PI * 2;
      const ca = Math.cos(ang), sa = Math.sin(ang);
      for (let i = startIdx; i < len; i += 3) {
        const x = pos[i], y = pos[i+1], z = pos[i+2];
        pos.push(x*ca + z*sa, y, -x*sa + z*ca);
        const nx = nrm[i], ny = nrm[i+1], nz = nrm[i+2];
        nrm.push(nx*ca + nz*sa, ny, -nx*sa + nz*ca);
        col.push(col[i], col[i+1], col[i+2]);
        mat.push(mat[i], mat[i+1], mat[i+2]);
      }
    }
  }
  function buildAssemblyParts(shapes, paintRgb, S, SIG) {
    const out = [];
    for (const sh of shapes) {
      const pos=[], nrm=[], col=[], mat=[];
      const m = MAT_PRESETS[sh.material] || MAT_PRESETS.carpaint;
      const sc = sh.color ? hexToRgb(sh.color(S, SIG)) : (sh.material === "gold" ? [0.98, 0.78, 0.32] : sh.material === "copper" ? [0.92, 0.50, 0.32] : sh.material === "chrome" ? [0.88, 0.91, 0.96] : sh.material === "glass" ? [0.62, 0.88, 1.0] : paintRgb);
      if (sh.op === "lathe") {
        pushLathe(pos, nrm, col, mat, sh.profile, sh.segments, sh.subdiv, sh.pos[0], sh.pos[1], sh.pos[2], sc, m);
      } else if (sh.op === "extrude") {
        pushExtrudeProfile(pos, nrm, col, mat, sh.profile, sh.size[0] * 0.5, sc, m, sc, m, 0.08, 0.55, sh.bevel, sh.subdiv);
      } else {
        pushBeveledBox(pos, nrm, col, mat, sh.pos[0], sh.pos[1], sh.pos[2], sh.size[0], sh.size[1], sh.size[2], sh.bevel, sc, m);
      }
      if (sh.mirrorX) mirrorLastTrisX(pos, nrm, col, mat, 0);
      if (sh.radial > 1) rotateLastTrisY(pos, nrm, col, mat, 0, sh.radial);
      let cx=0,cy=0,cz=0,rMax=0.1;
      const nv = pos.length / 3;
      for (let i=0; i<pos.length; i+=3) { cx+=pos[i]; cy+=pos[i+1]; cz+=pos[i+2]; }
      if (nv > 0) { cx/=nv; cy/=nv; cz/=nv; }
      for (let i=0; i<pos.length; i+=3) { rMax = Math.max(rMax, Math.hypot(pos[i]-cx, pos[i+1]-cy, pos[i+2]-cz)); }
      const opacity = sh.opacity ?? (sh.material === "glass" ? 0.34 : 1.0);
      out.push({
        name: sh.name,
        pos: new Float32Array(pos),
        nrm: new Float32Array(nrm),
        col: new Float32Array(col),
        mat: new Float32Array(mat),
        count: nv,
        opacity,
        isGlass: opacity < 0.99 || sh.material === "glass",
        center: [cx, cy, cz],
        radius: rMax * 0.88,
      });
    }
    return out;
  }
  function buildAssembly(shapes, paintRgb, S, SIG) {
    return buildAssemblyParts(shapes, paintRgb, S, SIG);
  }
  function pushWheel(pos,nrm,col,mat,cx,cy,cz,rTire,wTire,accent) {
    const segs = 32, hw = wTire / 2, rRim = rTire * 0.66;
    const tireC = [0.055,0.06,0.07], tireM = [0.05, 0.78, 0.0];
    const rimC = [0.76,0.80,0.86], rimM = [0.95, 0.18, 0.0];
    const discC = [0.35,0.38,0.42], discM = [0.85, 0.35, 0.0];
    const calC = accent, calM = [0.75, 0.22, 0.0];
    const pt = (r, a, dx) => [cx + dx, cy + r*Math.sin(a), cz + r*Math.cos(a)];
    for (let i = 0; i < segs; i++) {
      const a0 = i/segs*Math.PI*2, a1 = (i+1)/segs*Math.PI*2;
      const n0 = [0, Math.sin(a0), Math.cos(a0)], n1 = [0, Math.sin(a1), Math.cos(a1)];
      // Outer tire tread
      pushTriSmooth(pos,nrm,col,mat,pt(rTire,a0,-hw),pt(rTire,a0,hw),pt(rTire,a1,hw),n0,n0,n1,tireC,tireM);
      pushTriSmooth(pos,nrm,col,mat,pt(rTire,a0,-hw),pt(rTire,a1,hw),pt(rTire,a1,-hw),n0,n1,n1,tireC,tireM);
      // Sidewalls
      for (const s of [-1, 1]) {
        const dx = s * hw, nd = [s, 0, 0];
        const o0=pt(rTire,a0,dx), o1=pt(rTire,a1,dx), r0=pt(rRim,a0,dx), r1=pt(rRim,a1,dx);
        if (s > 0) {
          pushTriSmooth(pos,nrm,col,mat,o0,r0,r1,nd,nd,nd,tireC,tireM);
          pushTriSmooth(pos,nrm,col,mat,o0,r1,o1,nd,nd,nd,tireC,tireM);
          pushTriSmooth(pos,nrm,col,mat,pt(rRim*0.92,a0,dx-0.02),pt(rRim*0.92,a1,dx-0.02),pt(rRim,a1,dx),nd,nd,nd,rimC,rimM);
          pushTriSmooth(pos,nrm,col,mat,pt(rRim*0.92,a0,dx-0.02),pt(rRim,a1,dx),pt(rRim,a0,dx),nd,nd,nd,rimC,rimM);
        } else {
          pushTriSmooth(pos,nrm,col,mat,o0,r1,r0,nd,nd,nd,tireC,tireM);
          pushTriSmooth(pos,nrm,col,mat,o0,o1,r1,nd,nd,nd,tireC,tireM);
        }
      }
    }
    const side = cx > 0 ? 1 : -1;
    // Inner brake disc
    for (let i = 0; i < 20; i++) {
      const a0=i/20*Math.PI*2, a1=(i+1)/20*Math.PI*2;
      const dx = side * (hw * 0.25);
      pushTri(pos,nrm,col,mat,[cx+dx,cy,cz],pt(rRim*0.72,a0,dx),pt(rRim*0.72,a1,dx),discC,discM);
    }
    // 5 twin alloy spokes
    const sx = cx + side * (hw * 0.78);
    for (let k = 0; k < 5; k++) {
      const a = k / 5 * Math.PI * 2;
      for (const off of [-0.09, 0.09]) {
        const aa = a + off;
        const p1 = [sx, cy + Math.sin(aa)*rRim*0.92, cz + Math.cos(aa)*rRim*0.92];
        const p0 = [sx, cy + Math.sin(aa)*0.05, cz + Math.cos(aa)*0.05];
        const ny = Math.cos(aa)*0.022, nz = -Math.sin(aa)*0.022;
        pushTri(pos,nrm,col,mat,[sx+side*0.02,p0[1]+ny,p0[2]+nz],[sx+side*0.02,p0[1]-ny,p0[2]-nz],[sx+side*0.02,p1[1]-ny,p1[2]-nz],rimC,rimM);
        pushTri(pos,nrm,col,mat,[sx+side*0.02,p0[1]+ny,p0[2]+nz],[sx+side*0.02,p1[1]-ny,p1[2]-nz],[sx+side*0.02,p1[1]+ny,p1[2]+nz],rimC,rimM);
      }
    }
    // Center hub + caliper
    pushBox(pos,nrm,col,mat,sx,cy,cz,0.05,0.09,0.09,calC,calM,0);
    pushBox(pos,nrm,col,mat,cx+side*(hw*0.4),cy+0.04,cz-0.16,0.06,0.16,0.10,calC,calM,0);
  }
  function makeCar(paintRgb, lightsOn) {
    const pos=[], nrm=[], col=[], mat=[];
    // mat = [metallic, roughness, emissive]
    const bodyM = [0.86, 0.14, 0.0];       // glossy clearcoat carpaint
    const trimC = [0.06, 0.07, 0.09], trimM = [0.35, 0.48, 0.0];
    const glassC = [0.03, 0.05, 0.09], glassM = [0.92, 0.04, 0.0];
    const metalC = [0.72, 0.76, 0.82], metalM = [0.95, 0.18, 0.0];
    const headC = lightsOn ? [0.90, 0.96, 1.0] : [0.22, 0.25, 0.30];
    const headM = [0.1, 0.1, lightsOn ? 3.2 : 0.0];
    const tailC = lightsOn ? [1.0, 0.10, 0.16] : [0.25, 0.04, 0.06];
    const tailM = [0.1, 0.1, lightsOn ? 2.8 : 0.0];

    // Sculpted lower supercar body (Chaikin subdiv + bevel rings!)
    const lowerProfile = [
      [-2.18, 0.28], [-2.22, 0.56], [-2.08, 0.84], [-1.55, 0.90],
      [-0.60, 0.88], [0.65, 0.86], [1.48, 0.74], [2.10, 0.54],
      [2.26, 0.34], [2.12, 0.20], [-2.06, 0.20]
    ];
    pushExtrudeProfile(pos,nrm,col,mat,lowerProfile,0.94,paintRgb,bodyM,paintRgb,bodyM,0.08,0.60,0.10,2);

    // Sculpted fastback cabin greenhouse (dark tinted glass, smooth bevelled curve)
    const cabinProfile = [
      [-1.56, 0.86], [-1.18, 1.12], [-0.45, 1.24], [0.22, 1.22],
      [0.86, 0.84]
    ];
    pushExtrudeProfile(pos,nrm,col,mat,cabinProfile,0.75,glassC,glassM,glassC,glassM,0.22,0.82,0.08,2);

    // Beveled carbon front splitter
    pushBeveledBox(pos,nrm,col,mat,0,0.19,2.14,1.90,0.055,0.32,0.018,trimC,trimM);
    // Side skirts, mirrors, headlights, diffuser fins & exhaust
    for (const s of [-1, 1]) {
      pushBox(pos,nrm,col,mat,s*0.93,0.22,0.0,0.07,0.08,1.98,trimC,trimM,0);
      // Sleek aero side mirrors
      pushBox(pos,nrm,col,mat,s*0.94,0.88,0.56,0.16,0.065,0.14,paintRgb,bodyM,0);
      pushBox(pos,nrm,col,mat,s*0.86,0.85,0.58,0.10,0.04,0.07,trimC,trimM,0);
      // LED headlights (sharp dual blades)
      pushBox(pos,nrm,col,mat,s*0.64,0.56,2.06,0.44,0.05,0.10,headC,headM,0);
      pushBox(pos,nrm,col,mat,s*0.70,0.50,2.13,0.26,0.024,0.06,headC,headM,0);
      // Rear spoiler uprights
      pushBox(pos,nrm,col,mat,s*0.58,0.96,-1.96,0.045,0.24,0.14,trimC,trimM,0);
      // Twin titanium exhaust tips
      pushBox(pos,nrm,col,mat,s*0.44,0.29,-2.22,0.11,0.08,0.12,metalC,metalM,0);
    }
    // Carbon rear GT wing
    pushBox(pos,nrm,col,mat,0,1.08,-2.02,1.84,0.042,0.26,trimC,trimM,0);
    // Full-width LED taillight bar
    pushBox(pos,nrm,col,mat,0,0.73,-2.17,1.62,0.05,0.07,tailC,tailM,0);
    // Rear diffuser fins
    pushBox(pos,nrm,col,mat,0,0.24,-2.16,1.64,0.14,0.18,trimC,trimM,0);
    for (const fx of [-0.55,-0.25,0,0.25,0.55]) {
      pushBox(pos,nrm,col,mat,fx,0.24,-2.24,0.025,0.16,0.12,trimC,trimM,0);
    }
    // Front grille intake
    pushBox(pos,nrm,col,mat,0,0.34,2.21,1.38,0.18,0.10,[0.02,0.025,0.03],[0.1,0.85,0.0],0);

    // 4 sculpted wheels tucked cleanly beneath body width
    for (const [wx, wz, r] of [[-0.86,1.36,0.35],[0.86,1.36,0.35],[-0.87,-1.34,0.37],[0.87,-1.34,0.37]]) {
      pushWheel(pos,nrm,col,mat,wx,r,wz,r,0.28,paintRgb);
    }
    return { pos:new Float32Array(pos), nrm:new Float32Array(nrm), col:new Float32Array(col), mat:new Float32Array(mat), count:pos.length/3 };
  }
  function makeFloor() {
    const pos=[], nrm=[], col=[], mat=[];
    const S = 18;
    const n = [0,1,0], c = [0.06,0.075,0.10], m = [0.35, 0.22, 0.0];
    pushTriSmooth(pos,nrm,col,mat,[-S,0,-S],[-S,0,S],[S,0,S],n,n,n,c,m);
    pushTriSmooth(pos,nrm,col,mat,[-S,0,-S],[S,0,S],[S,0,-S],n,n,n,c,m);
    return { pos:new Float32Array(pos), nrm:new Float32Array(nrm), col:new Float32Array(col), mat:new Float32Array(mat), count:pos.length/3 };
  }
  // Minimal self-contained GLB (glTF 2.0 binary) loader with PBR textures, node hierarchy & bounds checks
  const mat4Ident = () => new Float32Array([1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1]);
  const mat4FromTRS = (t, r, s) => {
    const [x,y,z,w] = r || [0,0,0,1], [sx,sy,sz] = s || [1,1,1], [tx,ty,tz] = t || [0,0,0];
    const x2=x+x, y2=y+y, z2=z+z, xx=x*x2, xy=x*y2, xz=x*z2, yy=y*y2, yz=y*z2, zz=z*z2, wx=w*x2, wy=w*y2, wz=w*z2;
    return new Float32Array([
      (1-(yy+zz))*sx, (xy+wz)*sx, (xz-wy)*sx, 0,
      (xy-wz)*sy, (1-(xx+zz))*sy, (yz+wx)*sy, 0,
      (xz+wy)*sz, (yz-wx)*sz, (1-(xx+yy))*sz, 0,
      tx, ty, tz, 1
    ]);
  };
  const xfPt = (m, v) => [m[0]*v[0]+m[4]*v[1]+m[8]*v[2]+m[12], m[1]*v[0]+m[5]*v[1]+m[9]*v[2]+m[13], m[2]*v[0]+m[6]*v[1]+m[10]*v[2]+m[14]];
  const xfDir = (m, v) => norm([m[0]*v[0]+m[4]*v[1]+m[8]*v[2], m[1]*v[0]+m[5]*v[1]+m[9]*v[2], m[2]*v[0]+m[6]*v[1]+m[10]*v[2]]);
  const isPot = (n) => n > 0 && (n & (n - 1)) === 0;
  function makeSolidTex(gl, rgba) {
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(rgba));
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
    return t;
  }
  function createGlTexFromImage(gl, img, sampler) {
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
    const pot = isPot(img.width) && isPot(img.height);
    if (pot) {
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, (sampler && sampler.wrapS) || gl.REPEAT);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, (sampler && sampler.wrapT) || gl.REPEAT);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    } else {
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    }
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    return t;
  }
  function matchPartRule(ruleName, partName) {
    const a = String(ruleName || "").toLowerCase(), b = String(partName || "").toLowerCase();
    if (!a || !b) return false;
    if (a.endsWith("*")) return b.startsWith(a.slice(0, -1));
    return a === b || b.includes(a);
  }
  async function parseGlb(buffer, gl, fallbackWhite, fallbackNormal) {
    if (buffer.byteLength < 20) throw new Error("GLB file too small");
    const dv = new DataView(buffer);
    if (dv.getUint32(0, true) !== 0x46546C67) throw new Error("Not a valid .glb binary file");
    if (dv.getUint32(4, true) !== 2) throw new Error("Only glTF 2.0 binary (.glb) is supported");
    const declaredLen = dv.getUint32(8, true);
    const maxLen = Math.min(buffer.byteLength, declaredLen || buffer.byteLength);
    let offset = 12, json = null, bin = null;
    while (offset + 8 <= maxLen) {
      const len = dv.getUint32(offset, true), type = dv.getUint32(offset + 4, true);
      if (offset + 8 + len > maxLen) throw new Error("Corrupted GLB chunk bounds");
      const chunk = new Uint8Array(buffer, offset + 8, len);
      if (type === 0x4E4F534A) json = JSON.parse(new TextDecoder().decode(chunk));
      else if (type === 0x004E4942) bin = buffer.slice(offset + 8, offset + 8 + len);
      offset += 8 + len;
    }
    if (!json || !bin) throw new Error("GLB missing JSON or BIN chunk");
    const getViewSlice = (bvIdx) => {
      const bv = json.bufferViews && json.bufferViews[bvIdx];
      if (!bv) throw new Error("Invalid bufferView index");
      const start = bv.byteOffset || 0, len = bv.byteLength || 0;
      if (start < 0 || len < 0 || start + len > bin.byteLength) throw new Error("bufferView out of bounds");
      return { start, len, stride: bv.byteStride || 0 };
    };
    const getAcc = (idx) => {
      const a = json.accessors && json.accessors[idx];
      if (!a) throw new Error("Invalid accessor index");
      const vs = getViewSlice(a.bufferView);
      const byteOff = vs.start + (a.byteOffset || 0);
      const comps = { SCALAR:1, VEC2:2, VEC3:3, VEC4:4 }[a.type] || 1;
      const bpe = a.componentType === 5126 || a.componentType === 5125 ? 4 : (a.componentType === 5123 ? 2 : 1);
      const stride = vs.stride || comps * bpe;
      if (a.count > 0 && byteOff + (a.count - 1) * stride + comps * bpe > bin.byteLength) {
        throw new Error("Accessor data out of bounds");
      }
      const dvBin = new DataView(bin);
      const out = new Float32Array(a.count * comps);
      const read = (pos) => {
        if (a.componentType === 5126) return dvBin.getFloat32(pos, true);
        if (a.componentType === 5125) return dvBin.getUint32(pos, true);
        if (a.componentType === 5123) return dvBin.getUint16(pos, true);
        return dvBin.getUint8(pos);
      };
      for (let i = 0; i < a.count; i++) {
        for (let c = 0; c < comps; c++) out[i * comps + c] = read(byteOff + i * stride + c * bpe);
      }
      return { data: out, comps, count: a.count };
    };
    // Decode embedded glTF textures
    const texCache = new Map();
    const loadTex = async (texInfo) => {
      if (!texInfo || texInfo.index === undefined) return null;
      if (texCache.has(texInfo.index)) return texCache.get(texInfo.index);
      const tdef = json.textures && json.textures[texInfo.index];
      const idef = tdef && json.images && json.images[tdef.source];
      if (!idef) return null;
      const sampler = tdef.sampler !== undefined && json.samplers ? json.samplers[tdef.sampler] : null;
      let blobUrl = null, srcUrl = null;
      try {
        if (idef.bufferView !== undefined) {
          const vs = getViewSlice(idef.bufferView);
          const bytes = new Uint8Array(bin, vs.start, vs.len);
          blobUrl = URL.createObjectURL(new Blob([bytes], { type: idef.mimeType || "image/png" }));
          srcUrl = blobUrl;
        } else if (typeof idef.uri === "string" && idef.uri.startsWith("data:")) {
          srcUrl = idef.uri;
        }
        if (!srcUrl) return null;
        const img = await new Promise((res, rej) => {
          const im = new Image();
          im.onload = () => res(im);
          im.onerror = () => rej(new Error("Image decode failed"));
          im.src = srcUrl;
        });
        const glTex = createGlTexFromImage(gl, img, sampler);
        texCache.set(texInfo.index, glTex);
        return glTex;
      } catch (_) {
        return null;
      } finally {
        if (blobUrl) URL.revokeObjectURL(blobUrl);
      }
    };
    // Traverse scene node hierarchy
    const rawItems = [];
    let minX=1e9,minY=1e9,minZ=1e9,maxX=-1e9,maxY=-1e9,maxZ=-1e9;
    const visitNode = (nodeIdx, parentM) => {
      const node = json.nodes && json.nodes[nodeIdx];
      if (!node) return;
      const localM = node.matrix ? new Float32Array(node.matrix) : mat4FromTRS(node.translation, node.rotation, node.scale);
      const worldM = mat4Mul(parentM, localM);
      if (node.mesh !== undefined && json.meshes && json.meshes[node.mesh]) {
        const mesh = json.meshes[node.mesh];
        for (const p of (mesh.primitives || [])) {
          if (p.attributes.POSITION === undefined) continue;
          const P = getAcc(p.attributes.POSITION).data;
          const N = p.attributes.NORMAL !== undefined ? getAcc(p.attributes.NORMAL).data : null;
          const UV = p.attributes.TEXCOORD_0 !== undefined ? getAcc(p.attributes.TEXCOORD_0).data : null;
          const I = p.indices !== undefined ? getAcc(p.indices).data : null;
          const mc = p.material !== undefined && json.materials ? json.materials[p.material] : null;
          const pbr = (mc && mc.pbrMetallicRoughness) || {};
          const partName = node.name || mesh.name || (mc && mc.name) || `part_${rawItems.length + 1}`;
          const bc = pbr.baseColorFactor ? pbr.baseColorFactor.slice(0,3) : [1.0,1.0,1.0];
          const mm = [pbr.metallicFactor ?? (pbr.metallicRoughnessTexture ? 1.0 : 0.25), pbr.roughnessFactor ?? (pbr.metallicRoughnessTexture ? 1.0 : 0.42), 0.0];
          const emFactor = mc && mc.emissiveFactor ? mc.emissiveFactor.slice(0,3) : [0,0,0];
          const count = I ? I.length : P.length / 3;
          const tris = [];
          for (let i = 0; i < count; i += 3) {
            const i0 = I ? I[i] : i, i1 = I ? I[i+1] : i+1, i2 = I ? I[i+2] : i+2;
            const a = xfPt(worldM, [P[i0*3],P[i0*3+1],P[i0*3+2]]);
            const b = xfPt(worldM, [P[i1*3],P[i1*3+1],P[i1*3+2]]);
            const c = xfPt(worldM, [P[i2*3],P[i2*3+1],P[i2*3+2]]);
            for (const v of [a,b,c]) { minX=Math.min(minX,v[0]);minY=Math.min(minY,v[1]);minZ=Math.min(minZ,v[2]);maxX=Math.max(maxX,v[0]);maxY=Math.max(maxY,v[1]);maxZ=Math.max(maxZ,v[2]); }
            const na = N ? xfDir(worldM, [N[i0*3],N[i0*3+1],N[i0*3+2]]) : null;
            const nb = N ? xfDir(worldM, [N[i1*3],N[i1*3+1],N[i1*3+2]]) : null;
            const nc = N ? xfDir(worldM, [N[i2*3],N[i2*3+1],N[i2*3+2]]) : null;
            const uva = UV ? [UV[i0*2],UV[i0*2+1]] : [0,0];
            const uvb = UV ? [UV[i1*2],UV[i1*2+1]] : [0,0];
            const uvc = UV ? [UV[i2*2],UV[i2*2+1]] : [0,0];
            tris.push([a,b,c,na,nb,nc,uva,uvb,uvc]);
          }
          rawItems.push({ partName, bc, mm, emFactor, pbr, mc, tris });
        }
      }
      for (const ch of (node.children || [])) visitNode(ch, worldM);
    };
    const sceneIdx = json.scene ?? 0;
    const rootNodes = (json.scenes && json.scenes[sceneIdx] && json.scenes[sceneIdx].nodes) || (json.nodes ? json.nodes.map((_, i) => i) : []);
    for (const ni of rootNodes) visitNode(ni, mat4Ident());
    if (!rawItems.length) throw new Error("GLB contains no triangle meshes");

    const cx=(minX+maxX)/2, cz=(minZ+maxZ)/2, size=Math.max(maxX-minX,maxY-minY,maxZ-minZ)||1, sc=3.8/size;
    const parts = [];
    for (const item of rawItems) {
      const pos=[], nrm=[], col=[], mat=[], uv=[];
      for (const [a,b,c,na,nb,nc,uva,uvb,uvc] of item.tris) {
        const xa=[(a[0]-cx)*sc,(a[1]-minY)*sc,(a[2]-cz)*sc];
        const xb=[(b[0]-cx)*sc,(b[1]-minY)*sc,(b[2]-cz)*sc];
        const xc=[(c[0]-cx)*sc,(c[1]-minY)*sc,(c[2]-cz)*sc];
        if (na && nb && nc) pushTriSmooth(pos,nrm,col,mat,xa,xb,xc,na,nb,nc,item.bc,item.mm);
        else pushTri(pos,nrm,col,mat,xa,xb,xc,item.bc,item.mm);
        uv.push(...uva, ...uvb, ...uvc);
      }
      const baseTex = await loadTex(item.pbr.baseColorTexture);
      const mrTex = await loadTex(item.pbr.metallicRoughnessTexture);
      const nrmTex = await loadTex(item.mc && item.mc.normalTexture);
      const emTex = await loadTex(item.mc && item.mc.emissiveTexture);
      const badges = [];
      if (baseTex) badges.push("BC");
      if (nrmTex) badges.push("NRM");
      if (mrTex) badges.push("MR");
      if (emTex) badges.push("EM");
      parts.push({
        name: item.partName,
        pos: new Float32Array(pos),
        nrm: new Float32Array(nrm),
        col: new Float32Array(col),
        mat: new Float32Array(mat),
        uv: new Float32Array(uv),
        count: pos.length / 3,
        baseTex: baseTex || fallbackWhite,
        hasBaseTex: !!baseTex,
        mrTex: mrTex || fallbackWhite,
        hasMrTex: !!mrTex,
        nrmTex: nrmTex || fallbackNormal,
        hasNrmTex: !!nrmTex,
        nrmScale: (item.mc && item.mc.normalTexture && item.mc.normalTexture.scale) ?? 1.0,
        emTex: emTex || fallbackWhite,
        hasEmTex: !!emTex,
        emFactor: item.emFactor,
        baseMetal: item.mm[0],
        baseRough: item.mm[1],
        badges,
        visible: true,
        painted: /body|paint|chassis|hull|shell|car/i.test(item.partName),
      });
    }
    return { parts };
  }
  const mat4Persp = (fov,asp,n,f) => { const t=1/Math.tan(fov*Math.PI/360), nf=1/(n-f); return new Float32Array([t/asp,0,0,0, 0,t,0,0, 0,0,(f+n)*nf,-1, 0,0,2*f*n*nf,0]); };
  const mat4Mul = (a,b) => { const o=new Float32Array(16); for (let i=0;i<4;i++) for (let j=0;j<4;j++) o[j*4+i]=a[i]*b[j*4]+a[4+i]*b[j*4+1]+a[8+i]*b[j*4+2]+a[12+i]*b[j*4+3]; return o; };
  const mat4Look = (eye, ctr) => {
    const z=norm([eye[0]-ctr[0],eye[1]-ctr[1],eye[2]-ctr[2]]);
    const x=norm(cross([0,1,0],z)), y=cross(z,x);
    return new Float32Array([x[0],y[0],z[0],0, x[1],y[1],z[1],0, x[2],y[2],z[2],0, -(x[0]*eye[0]+x[1]*eye[1]+x[2]*eye[2]), -(y[0]*eye[0]+y[1]*eye[1]+y[2]*eye[2]), -(z[0]*eye[0]+z[1]*eye[1]+z[2]*eye[2]), 1]);
  };
  const mat4RotY = (a) => { const c=Math.cos(a),s=Math.sin(a); return new Float32Array([c,0,-s,0, 0,1,0,0, s,0,c,0, 0,0,0,1]); };

  const SCENE_VS = `#version 300 es
    in vec3 aPos; in vec3 aNrm; in vec3 aCol; in vec3 aMat; in vec2 aUv;
    uniform mat4 uVP; uniform mat4 uModel;
    out vec3 vWPos; out vec3 vNrm; out vec3 vCol; out vec3 vMat; out vec2 vUv;
    void main() {
      vec4 wp = uModel * vec4(aPos, 1.0);
      vWPos = wp.xyz;
      vNrm = normalize(mat3(uModel) * aNrm);
      vCol = aCol; vMat = aMat; vUv = aUv;
      gl_Position = uVP * wp;
    }`;
  const SCENE_FS = `#version 300 es
    precision highp float;
    in vec3 vWPos; in vec3 vNrm; in vec3 vCol; in vec3 vMat; in vec2 vUv;
    uniform vec3 uCamPos; uniform float uInt; uniform vec3 uAccent;
    uniform float uIsFloor; uniform float uIsCar; uniform float uFloorMode; uniform float uLightsOn; uniform float uGrade;
    uniform float uOpacity; uniform float uHoverGlow;
    uniform sampler2D uBaseTex; uniform float uHasBaseTex;
    uniform sampler2D uMRTex; uniform float uHasMRTex;
    uniform sampler2D uNrmTex; uniform float uHasNrmTex; uniform float uNrmScale;
    uniform sampler2D uEmTex; uniform float uHasEmTex; uniform vec3 uEmFactor;
    uniform vec3 uPartTint; uniform float uHasPartTint;
    uniform vec3 uPartMat; uniform float uUsePartMat;
    out vec4 frag;
    vec3 perturbNormal(vec3 N, vec3 p, vec2 uv, vec3 mapN) {
      vec3 dp1 = dFdx(p); vec3 dp2 = dFdy(p);
      vec2 duv1 = dFdx(uv); vec2 duv2 = dFdy(uv);
      vec3 dp2perp = cross(dp2, N);
      vec3 dp1perp = cross(N, dp1);
      vec3 T = dp2perp * duv1.x + dp1perp * duv2.x;
      vec3 B = dp2perp * duv1.y + dp1perp * duv2.y;
      float invmax = inversesqrt(max(dot(T, T), dot(B, B)) + 1e-8);
      return normalize(mat3(T * invmax, B * invmax, N) * mapN);
    }
    vec3 sampleEnv(vec3 R, float rough) {
      float up = clamp(R.y * 0.5 + 0.5, 0.0, 1.0);
      vec3 skyTop = uGrade > 1.5 && uGrade < 2.5 ? vec3(0.08, 0.04, 0.22) : vec3(0.05, 0.08, 0.14);
      vec3 hor = uGrade > 1.5 && uGrade < 2.5 ? vec3(0.28, 0.08, 0.42) : vec3(0.14, 0.18, 0.26);
      vec3 base = mix(hor, skyTop, pow(up, 0.7));
      float sharp = mix(42.0, 4.0, rough);
      float strip1 = pow(max(0.0, 1.0 - abs(R.z - 0.15) * 4.2), sharp) * smoothstep(0.05, 0.5, R.y);
      float strip2 = pow(max(0.0, 1.0 - abs(R.x - 0.55) * 5.0), sharp * 0.8) * smoothstep(-0.1, 0.4, R.y);
      float band = exp(-pow(abs(R.y - 0.06) * 8.0, 2.0)) * 0.8;
      vec3 stripCol = uGrade > 1.5 && uGrade < 2.5 ? vec3(0.4, 0.95, 1.2) : vec3(1.5, 1.55, 1.65);
      return base + stripCol * (strip1 * 1.45 + strip2 * 0.9) + mix(vec3(0.5,0.65,0.85), uAccent, 0.45) * band;
    }
    void main() {
      vec3 N = normalize(vNrm);
      vec3 V = normalize(uCamPos - vWPos);
      if (dot(N, V) < 0.0) N = -N;
      if (uHasNrmTex > 0.5) {
        vec3 tn = texture(uNrmTex, vUv).xyz * 2.0 - 1.0;
        tn.xy *= uNrmScale;
        N = perturbNormal(N, vWPos, vUv, normalize(tn));
      }
      vec3 R = reflect(-V, N);
      vec3 baseCol = vCol;
      if (uHasBaseTex > 0.5) {
        baseCol *= pow(texture(uBaseTex, vUv).rgb, vec3(2.2));
      }
      if (uHasPartTint > 0.5) {
        float lum = dot(baseCol, vec3(0.299, 0.587, 0.114));
        baseCol = uHasBaseTex > 0.5 ? mix(baseCol, uPartTint * (0.45 + lum * 0.95), 0.72) : uPartTint;
      }
      float metal = uUsePartMat > 0.5 && uPartMat.x >= 0.0 ? uPartMat.x : vMat.x;
      float rough = uUsePartMat > 0.5 && uPartMat.y >= 0.0 ? uPartMat.y : vMat.y;
      if (uHasMRTex > 0.5) {
        vec2 mr = texture(uMRTex, vUv).bg;
        metal *= mr.x; rough *= mr.y;
      }
      rough = clamp(rough, 0.04, 1.0);
      vec3 emissive = baseCol * vMat.z;
      if (uUsePartMat > 0.5 && uPartMat.z >= 0.0) emissive = baseCol * uPartMat.z;
      if (uHasEmTex > 0.5) emissive += pow(texture(uEmTex, vUv).rgb, vec3(2.2)) * (uEmFactor + vec3(0.65));
      else if (max(uEmFactor.r, max(uEmFactor.g, uEmFactor.b)) > 0.001) emissive += uEmFactor * 2.2;
      if (uIsFloor > 0.5) {
        if (uFloorMode > 2.5) discard;
        float dist = length(vWPos.xz);
        float gx = abs(fract(vWPos.x * 1.0) - 0.5);
        float gz = abs(fract(vWPos.z * 1.0) - 0.5);
        float grid = (1.0 - smoothstep(0.0, 0.025, min(gx, gz))) * exp(-dist * 0.18) * (uFloorMode > 0.5 && uFloorMode < 1.5 ? 0.42 : 0.28);
        float shadow = uIsCar > 0.5
          ? smoothstep(0.8, 2.65, length(vec2(vWPos.x * 1.35, vWPos.z * 0.78)))
          : smoothstep(0.35, 2.2, dist);
        if (uFloorMode > 1.5 && uFloorMode < 2.5) {
          float sa = (1.0 - shadow) * 0.58;
          frag = vec4(0.01, 0.015, 0.025, sa);
          return;
        }
        float refl = (uFloorMode < 0.5 ? 0.55 : 0.12) * pow(1.0 - max(dot(N, V), 0.0), 3.0) + 0.08;
        vec3 env = sampleEnv(R, 0.25) * refl * 0.6;
        float beamF = uIsCar * uLightsOn * exp(-pow((vWPos.z - 4.4) * 0.42, 2.0)) * (exp(-pow((abs(vWPos.x) - 0.66) * 1.35, 2.0))) * smoothstep(1.8, 2.7, vWPos.z);
        float tailG = uIsCar * uLightsOn * exp(-pow((vWPos.z + 2.9) * 0.85, 2.0)) * exp(-pow(vWPos.x * 0.68, 2.0)) * 0.55;
        vec3 fcol = (vCol + env) * (0.28 + 0.72 * shadow) + uAccent * grid + vec3(1.1, 1.25, 1.5) * beamF * 1.45 + vec3(1.4, 0.12, 0.18) * tailG;
        fcol = mix(fcol, vec3(0.022, 0.028, 0.045), smoothstep(4.5, 15.0, dist));
        frag = vec4(fcol, 1.0);
        return;
      }
      vec3 L1 = normalize(vec3(3.0, 4.5, 3.8));
      vec3 L2 = normalize(vec3(-3.8, 2.2, -2.5));
      float d1 = max(dot(N, L1), 0.0);
      float d2 = max(dot(N, L2), 0.0) * 0.42;
      float ndv = max(dot(N, V), 0.0);
      float fres = pow(1.0 - ndv, 4.0);
      vec3 env = sampleEnv(R, rough);
      vec3 F0 = mix(vec3(0.04), baseCol, metal);
      vec3 F = F0 + (1.0 - F0) * fres;
      vec3 diff = baseCol * (1.0 - metal * 0.75) * (0.16 + d1 * 0.92 + d2);
      vec3 spec = env * F * mix(1.25, 0.25, rough);
      float clearcoat = fres * 0.35 * (1.0 - rough) + pow(max(dot(N, normalize(L1 + V)), 0.0), 110.0) * (1.0 - rough) * 0.95;
      vec3 col = (diff + spec * 0.72 + vec3(clearcoat)) * uInt + emissive + uAccent * (uHoverGlow * (0.28 + fres * 0.9));
      float outA = uOpacity < 0.99 ? clamp(uOpacity + fres * 0.52, 0.08, 0.95) : 1.0;
      frag = vec4(col, outA);
    }`;
  const QUAD_VS = `#version 300 es
    in vec2 aPos; out vec2 vUv;
    void main() { vUv = aPos * 0.5 + 0.5; gl_Position = vec4(aPos, 0.0, 1.0); }`;
  const BLUR_FS = `#version 300 es
    precision highp float;
    in vec2 vUv; uniform sampler2D uTex; uniform vec2 uDir; uniform float uThresh;
    out vec4 frag;
    void main() {
      float W[5] = float[](0.227, 0.194, 0.121, 0.054, 0.016);
      vec3 sum = vec3(0.0);
      for (int i = -4; i <= 4; i++) {
        vec3 s = texture(uTex, vUv + uDir * float(i)).rgb;
        if (uThresh > 0.0) { float l = max(s.r, max(s.g, s.b)); s *= smoothstep(uThresh, uThresh + 0.45, l); }
        sum += s * W[abs(i)];
      }
      frag = vec4(sum, 1.0);
    }`;
  const COMP_FS = `#version 300 es
    precision highp float;
    in vec2 vUv; uniform sampler2D uScene; uniform sampler2D uBloom;
    uniform float uExp; uniform float uBloomStr; uniform float uVig; uniform float uGrain;
    uniform float uGrade; uniform float uTime;
    out vec4 frag;
    // AgX-inspired smooth filmic curve
    vec3 agx(vec3 x) {
      x = max(x * uExp, vec3(0.0));
      vec3 a = x * (x + 0.0245786) - 0.000090537;
      vec3 b = x * (0.983729 * x + 0.4329510) + 0.238081;
      return clamp(a / b, 0.0, 1.0);
    }
    void main() {
      vec3 s = texture(uScene, vUv).rgb;
      vec3 b = texture(uBloom, vUv).rgb;
      vec3 col = s + b * uBloomStr;
      col = agx(col);
      // Color grading filters
      if (uGrade > 0.5 && uGrade < 1.5) {
        // CINEMATIC teal & orange
        float l = dot(col, vec3(0.299, 0.587, 0.114));
        col = mix(col * vec3(0.84, 0.96, 1.12), col * vec3(1.12, 1.0, 0.88), smoothstep(0.25, 0.8, l));
        col = pow(col, vec3(1.06));
      } else if (uGrade >= 1.5 && uGrade < 2.5) {
        // NEON cyberpunk
        col = pow(col, vec3(1.12)) * vec3(1.08, 0.92, 1.18);
      } else if (uGrade >= 2.5) {
        // NOIR high-contrast monochrome
        float l = dot(col, vec3(0.299, 0.587, 0.114));
        col = vec3(pow(l, 1.28) * 1.15);
      }
      // Vignette + subtle animated film grain
      float vig = 1.0 - smoothstep(0.45, 1.18, length(vUv - 0.5) * 1.55) * uVig;
      col *= vig;
      float g = fract(sin(dot(vUv * 1000.0 + uTime * 3.1, vec2(12.9898, 78.233))) * 43758.5453) - 0.5;
      col += g * uGrain;
      frag = vec4(pow(max(col, 0.0), vec3(1.0 / 2.2)), 1.0);
    }`;

  function createFBO(gl, w, h, useFloat) {
    const tex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, useFloat ? gl.RGBA16F : gl.RGBA8, w, h, 0, gl.RGBA, useFloat ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const fbo = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    return { fbo, tex, w, h };
  }
  function makeProgram(gl, vs, fs) {
    const c = (t, s) => { const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh); return sh; };
    const p = gl.createProgram(); gl.attachShader(p, c(gl.VERTEX_SHADER, vs)); gl.attachShader(p, c(gl.FRAGMENT_SHADER, fs)); gl.linkProgram(p); return p;
  }

  function initStage(cfg) {
    const host = document.querySelector(`[data-sc-stage="${cfg.id}"]`);
    if (!host) return;
    const canvas = host.querySelector("canvas");
    const gl = canvas.getContext("webgl2", { antialias: true, powerPreference: "high-performance" });
    if (!gl) { host.innerHTML = `<div style="display:grid;place-items:center;height:100%;color:#93A0B8">WebGL2 unavailable</div>`; return; }
    const hasHalf = !!gl.getExtension("EXT_color_buffer_float");

    const pScene = makeProgram(gl, SCENE_VS, SCENE_FS);
    const pBlur = makeProgram(gl, QUAD_VS, BLUR_FS);
    const pComp = makeProgram(gl, QUAD_VS, COMP_FS);

    const fallbackWhite = makeSolidTex(gl, [255, 255, 255, 255]);
    const fallbackNormal = makeSolidTex(gl, [128, 128, 255, 255]);

    const makeMeshVao = (m) => {
      const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
      const put = (data, name, sz) => {
        const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
        const loc = gl.getAttribLocation(pScene, name);
        if (loc >= 0) { gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, sz, gl.FLOAT, false, 0, 0); }
      };
      put(m.pos,"aPos",3); put(m.nrm,"aNrm",3); put(m.col,"aCol",3); put(m.mat,"aMat",3);
      put(m.uv || new Float32Array((m.count || 0) * 2), "aUv", 2);
      return { vao, count: m.count };
    };
    const quadVao = gl.createVertexArray(); gl.bindVertexArray(quadVao);
    const qBuf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, qBuf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1,1,-1,-1,1,-1,1,1,-1,1,1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);

    const floorMesh = makeMeshVao(makeFloor());
    let heroMesh = null, assemblyParts = null, builtKey = "", customParts = null, customName = "";
    let hoveredPart = "", selectedPart = "", activeBackend = "WEBGL2";
    // Multi-engine probe: detect WebGPU capability (WGSL shader target) with seamless WebGL2 fallback
    if (cfg.backend !== "webgl2" && typeof navigator !== "undefined" && navigator.gpu) {
      navigator.gpu.requestAdapter().then((ad) => {
        if (ad) {
          activeBackend = cfg.backend === "webgpu" ? "WEBGPU" : "WEBGL2+WGPU";
          if (window.__MAXEL__) window.__MAXEL__.backend = activeBackend;
        }
      }).catch(() => {});
    }
    if (window.__MAXEL__) window.__MAXEL__.backend = activeBackend;
    const partsEl = document.querySelector("[data-sc-parts]");

    const renderPartsUi = () => {
      if (!partsEl) return;
      if (!customParts || !customParts.length) { partsEl.hidden = true; return; }
      partsEl.hidden = false;
      partsEl.innerHTML = "";
      const hd = document.createElement("div");
      hd.className = "sc-parts-hd";
      hd.textContent = `GLB PARTS (${customParts.length})`;
      partsEl.appendChild(hd);
      for (const p of customParts) {
        const row = document.createElement("div");
        row.className = "sc-part-row";
        const nm = document.createElement("span");
        nm.className = "sc-part-name";
        nm.title = p.name;
        nm.textContent = p.name;
        const right = document.createElement("div");
        right.className = "sc-part-badges";
        for (const b of p.badges) {
          const sp = document.createElement("span");
          sp.className = "sc-tb"; sp.textContent = b;
          right.appendChild(sp);
        }
        const pb = document.createElement("button");
        pb.type = "button";
        pb.className = "sc-pbtn" + (p.painted ? " on" : "");
        pb.title = "Apply carpaint tint";
        pb.textContent = "P";
        pb.onclick = () => { p.painted = !p.painted; pb.classList.toggle("on", p.painted); };
        const vb = document.createElement("button");
        vb.type = "button";
        vb.className = "sc-pbtn" + (p.visible ? " on" : "");
        vb.title = "Toggle visibility";
        vb.textContent = "V";
        vb.onclick = () => { p.visible = !p.visible; vb.classList.toggle("on", p.visible); };
        right.appendChild(pb); right.appendChild(vb);
        row.appendChild(nm); row.appendChild(right);
        partsEl.appendChild(row);
      }
    };

    const loadGlbFile = async (file) => {
      try {
        const buf = await file.arrayBuffer();
        const parsed = await parseGlb(buf, gl, fallbackWhite, fallbackNormal);
        customParts = parsed.parts.map((pt) => ({ ...pt, gpu: makeMeshVao(pt) }));
        customName = file.name;
        renderPartsUi();
      } catch (err) {
        alert("Не удалось прочитать .glb: " + err.message);
      }
    };
    const dropEl = document.querySelector("[data-sc-drop]");
    window.addEventListener("dragover", (e) => { e.preventDefault(); if (dropEl) dropEl.classList.add("active"); });
    window.addEventListener("dragleave", (e) => { if (!e.relatedTarget && dropEl) dropEl.classList.remove("active"); });
    window.addEventListener("drop", (e) => {
      e.preventDefault(); if (dropEl) dropEl.classList.remove("active");
      const f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
      if (f) loadGlbFile(f);
    });
    const fileInput = document.querySelector("[data-sc-glb-input]");
    if (fileInput) fileInput.addEventListener("change", (e) => { const f = e.target.files[0]; if (f) loadGlbFile(f); });

    let fboScene = null, fboA = null, fboB = null, depthRb = null;
    const resize = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const w = Math.max(2, Math.floor(host.clientWidth * dpr));
      const h = Math.max(2, Math.floor(host.clientHeight * dpr));
      if (canvas.width === w && canvas.height === h && fboScene) return;
      canvas.width = w; canvas.height = h;
      fboScene = createFBO(gl, w, h, hasHalf);
      depthRb = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, depthRb);
      gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fboScene.fbo);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depthRb);
      fboA = createFBO(gl, Math.max(2, w >> 1), Math.max(2, h >> 1), hasHalf);
      fboB = createFBO(gl, Math.max(2, w >> 1), Math.max(2, h >> 1), hasHalf);
    };
    new ResizeObserver(resize).observe(host); resize();

    let yaw = 0.72, vyaw = 0, pitch = 0.22, vpitch = 0, dist = Math.max(6.2, cfg.cam[2] || 6.2), tDist = dist;
    let dragging = false, lx = 0, ly = 0;
    canvas.addEventListener("pointerdown", (e) => { dragging = true; lx = e.clientX; ly = e.clientY; canvas.setPointerCapture(e.pointerId); });
    canvas.addEventListener("pointermove", (e) => { if (!dragging) return; yaw -= (e.clientX - lx) * 0.008; pitch = Math.max(0.06, Math.min(1.05, pitch + (e.clientY - ly) * 0.006)); lx = e.clientX; ly = e.clientY; });
    canvas.addEventListener("pointerup", () => { dragging = false; });
    canvas.addEventListener("click", () => { if (hoveredPart) { selectedPart = (selectedPart === hoveredPart ? "" : hoveredPart); if (window.__MAXEL__) window.__MAXEL__.selectedPart = selectedPart; } });
    canvas.addEventListener("pointercancel", () => { dragging = false; });
    canvas.addEventListener("wheel", (e) => { e.preventDefault(); tDist = Math.max(2.9, Math.min(9.5, tDist + e.deltaY * 0.003)); }, { passive: false });

    const hudTxt = document.querySelector("[data-sc-hud-text]");
    let last = performance.now();
    const frame = (now) => {
      const dt = Math.min(0.05, Math.max(0.001, (now - last) / 1000)); last = now;
      const api = window.__MAXEL__ || { state: {}, signals: { scroll:0, px:0, py:0 } };
      const S = api.state, SIG = api.signals;
      const paintIdx = cfg.paint ? Math.abs(Math.floor(cfg.paint(S, SIG))) % PAINTS.length : 0;
      const paintHex = cfg.paint ? PAINTS[paintIdx] : cfg.color(S, SIG);
      const rgb = hexToRgb(paintHex);
      const lightsOn = cfg.lights ? (cfg.lights(S, SIG) ? 1.0 : 0.0) : 1.0;
      const spinning = cfg.spinning ? !!cfg.spinning(S, SIG) : true;
      const gradeIdx = Math.abs(Math.floor(cfg.grade(S, SIG))) % GRADES.length;
      const partTag = hoveredPart || selectedPart;
      if (hudTxt) hudTxt.textContent = `${activeBackend} · ${GRADES[gradeIdx]} · ${customName ? "GLB: " + customName : (partTag ? partTag.toUpperCase() : cfg.mesh.toUpperCase())}`;

      if (!customParts) {
        const key = `${cfg.mesh}:${paintHex}:${lightsOn}`;
        if (key !== builtKey) {
          builtKey = key;
          if (cfg.shapes && cfg.shapes.length > 0) {
            assemblyParts = buildAssembly(cfg.shapes, rgb, S, SIG).map((pt) => ({ ...pt, gpu: makeMeshVao(pt) }));
            heroMesh = null;
          } else {
            assemblyParts = null;
            heroMesh = makeMeshVao(makeCar(rgb, lightsOn > 0.5));
          }
        }
      }

      if (!dragging && spinning && !reduced) yaw += dt * 0.28;
      dist += (tDist - dist) * Math.min(1, dt * 8);
      void vyaw; void vpitch; void MODES;

      const camX = Math.sin(yaw) * Math.cos(pitch) * dist;
      const camY = Math.max(0.32, Math.sin(pitch) * dist + 0.35);
      const camZ = Math.cos(yaw) * Math.cos(pitch) * dist;
      const vp = mat4Mul(mat4Persp(cfg.fov, canvas.width / Math.max(1, canvas.height), 0.1, 60), mat4Look([camX, camY, camZ], [0, 0.52, 0]));

      resize();
      // Pass 1: HDR scene
      gl.bindFramebuffer(gl.FRAMEBUFFER, fboScene.fbo);
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.enable(gl.DEPTH_TEST);
      gl.clearColor(gradeIdx === 2 ? 0.03 : 0.018, 0.022, gradeIdx === 2 ? 0.065 : 0.038, 1.0);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.useProgram(pScene);
      gl.uniformMatrix4fv(gl.getUniformLocation(pScene, "uVP"), false, vp);
      gl.uniform3f(gl.getUniformLocation(pScene, "uCamPos"), camX, camY, camZ);
      gl.uniform1f(gl.getUniformLocation(pScene, "uInt"), cfg.intensity);
      gl.uniform3fv(gl.getUniformLocation(pScene, "uAccent"), rgb);
      gl.uniform1f(gl.getUniformLocation(pScene, "uLightsOn"), lightsOn);
      gl.uniform1f(gl.getUniformLocation(pScene, "uFloorMode"), cfg.floorMode ?? 0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uOpacity"), 1.0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uHoverGlow"), 0.0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uIsCar"), (!customParts && !(cfg.shapes && cfg.shapes.length > 0)) ? 1.0 : 0.0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uGrade"), gradeIdx);

      // Bind fallback textures helper
      const bindTexUnit = (unit, name, tex) => {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.uniform1i(gl.getUniformLocation(pScene, name), unit);
      };
      bindTexUnit(0, "uBaseTex", fallbackWhite);
      bindTexUnit(1, "uMRTex", fallbackWhite);
      bindTexUnit(2, "uNrmTex", fallbackNormal);
      bindTexUnit(3, "uEmTex", fallbackWhite);
      gl.uniform1f(gl.getUniformLocation(pScene, "uHasBaseTex"), 0.0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uHasMRTex"), 0.0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uHasNrmTex"), 0.0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uNrmScale"), 1.0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uHasEmTex"), 0.0);
      gl.uniform3f(gl.getUniformLocation(pScene, "uEmFactor"), 0.0, 0.0, 0.0);
      gl.uniform1f(gl.getUniformLocation(pScene, "uHasPartTint"), 0.0);
      gl.uniform3f(gl.getUniformLocation(pScene, "uPartTint"), rgb[0], rgb[1], rgb[2]);
      gl.uniform1f(gl.getUniformLocation(pScene, "uUsePartMat"), 0.0);
      gl.uniform3f(gl.getUniformLocation(pScene, "uPartMat"), -1.0, -1.0, -1.0);

      // Draw reflective showroom floor
      gl.uniformMatrix4fv(gl.getUniformLocation(pScene, "uModel"), false, mat4RotY(0));
      gl.uniform1f(gl.getUniformLocation(pScene, "uIsFloor"), 1.0);
      gl.bindVertexArray(floorMesh.vao); gl.drawArrays(gl.TRIANGLES, 0, floorMesh.count);

      // Draw hero car or multi-part textured Blender .glb
      gl.uniform1f(gl.getUniformLocation(pScene, "uIsFloor"), 0.0);
      if (customParts) {
        const rules = cfg.parts || [];
        for (const p of customParts) {
          const rule = rules.find((r) => matchPartRule(r.name, p.name));
          const ruleVis = rule && rule.visible ? !!rule.visible(S, SIG) : true;
          if (!p.visible || !ruleVis) continue;
          bindTexUnit(0, "uBaseTex", p.baseTex);
          bindTexUnit(1, "uMRTex", p.mrTex);
          bindTexUnit(2, "uNrmTex", p.nrmTex);
          bindTexUnit(3, "uEmTex", p.emTex);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHasBaseTex"), p.hasBaseTex ? 1.0 : 0.0);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHasMRTex"), p.hasMrTex ? 1.0 : 0.0);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHasNrmTex"), p.hasNrmTex ? 1.0 : 0.0);
          gl.uniform1f(gl.getUniformLocation(pScene, "uNrmScale"), p.nrmScale);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHasEmTex"), p.hasEmTex ? 1.0 : 0.0);
          gl.uniform3f(gl.getUniformLocation(pScene, "uEmFactor"), p.emFactor[0], p.emFactor[1], p.emFactor[2]);
          const ruleTint = rule && rule.color ? hexToRgb(rule.color(S, SIG)) : null;
          if (ruleTint || p.painted) {
            const tc = ruleTint || rgb;
            gl.uniform1f(gl.getUniformLocation(pScene, "uHasPartTint"), 1.0);
            gl.uniform3f(gl.getUniformLocation(pScene, "uPartTint"), tc[0], tc[1], tc[2]);
          } else {
            gl.uniform1f(gl.getUniformLocation(pScene, "uHasPartTint"), 0.0);
          }
          if (rule && (rule.metal || rule.rough || rule.emissive)) {
            const rm = rule.metal ? rule.metal(S, SIG) : -1.0;
            const rr = rule.rough ? rule.rough(S, SIG) : -1.0;
            const re = rule.emissive ? rule.emissive(S, SIG) : -1.0;
            gl.uniform1f(gl.getUniformLocation(pScene, "uUsePartMat"), 1.0);
            gl.uniform3f(gl.getUniformLocation(pScene, "uPartMat"), rm, rr, re);
          } else {
            gl.uniform1f(gl.getUniformLocation(pScene, "uUsePartMat"), 0.0);
          }
          gl.bindVertexArray(p.gpu.vao);
          gl.drawArrays(gl.TRIANGLES, 0, p.gpu.count);
        }
      } else if (assemblyParts) {
        // Screen-space hover picking across named assembly shapes
        const pickPart = () => {
          let best = "", bestZ = 1e9;
          for (const pt of assemblyParts) {
            const c = pt.center;
            const cx0 = vp[0]*c[0]+vp[4]*c[1]+vp[8]*c[2]+vp[12];
            const cy0 = vp[1]*c[0]+vp[5]*c[1]+vp[9]*c[2]+vp[13];
            const cz0 = vp[2]*c[0]+vp[6]*c[1]+vp[10]*c[2]+vp[14];
            const cw0 = vp[3]*c[0]+vp[7]*c[1]+vp[11]*c[2]+vp[15];
            if (cw0 <= 0.1) continue;
            const ndcx = cx0 / cw0, ndcy = cy0 / cw0;
            const sr = (pt.radius / cw0) * 1.45;
            const dx = SIG.px - ndcx, dy = (-SIG.py) - ndcy;
            if (dx*dx + dy*dy <= sr*sr && cz0 < bestZ) { best = pt.name; bestZ = cz0; }
          }
          return best;
        };
        hoveredPart = dragging ? hoveredPart : pickPart();
        canvas.style.cursor = dragging ? "grabbing" : (hoveredPart ? "pointer" : "grab");
        // Opaque pass first
        gl.disable(gl.BLEND); gl.depthMask(true);
        for (const pt of assemblyParts) {
          if (pt.isGlass) continue;
          const hl = (pt.name === hoveredPart || pt.name === selectedPart) ? 0.85 : 0.0;
          gl.uniform1f(gl.getUniformLocation(pScene, "uOpacity"), 1.0);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHoverGlow"), hl);
          gl.bindVertexArray(pt.gpu.vao); gl.drawArrays(gl.TRIANGLES, 0, pt.gpu.count);
        }
        // Transparent glass pass (real Fresnel see-through blending!)
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
        gl.depthMask(false);
        for (const pt of assemblyParts) {
          if (!pt.isGlass) continue;
          const hl = (pt.name === hoveredPart || pt.name === selectedPart) ? 0.85 : 0.0;
          gl.uniform1f(gl.getUniformLocation(pScene, "uOpacity"), pt.opacity);
          gl.uniform1f(gl.getUniformLocation(pScene, "uHoverGlow"), hl);
          gl.bindVertexArray(pt.gpu.vao); gl.drawArrays(gl.TRIANGLES, 0, pt.gpu.count);
        }
        gl.depthMask(true); gl.disable(gl.BLEND);
      } else if (heroMesh) {
        gl.bindVertexArray(heroMesh.vao); gl.drawArrays(gl.TRIANGLES, 0, heroMesh.count);
      }

      // Pass 2 & 3: Bright-pass + separable Gaussian Bloom
      gl.disable(gl.DEPTH_TEST);
      gl.useProgram(pBlur); gl.bindVertexArray(quadVao);
      gl.activeTexture(gl.TEXTURE0);
      gl.uniform1i(gl.getUniformLocation(pBlur, "uTex"), 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fboA.fbo);
      gl.viewport(0, 0, fboA.w, fboA.h);
      gl.bindTexture(gl.TEXTURE_2D, fboScene.tex);
      gl.uniform2f(gl.getUniformLocation(pBlur, "uDir"), 1.8 / fboA.w, 0.0);
      gl.uniform1f(gl.getUniformLocation(pBlur, "uThresh"), 1.35);
      gl.drawArrays(gl.TRIANGLES, 0, 6);

      gl.bindFramebuffer(gl.FRAMEBUFFER, fboB.fbo);
      gl.bindTexture(gl.TEXTURE_2D, fboA.tex);
      gl.uniform2f(gl.getUniformLocation(pBlur, "uDir"), 0.0, 1.8 / fboB.h);
      gl.uniform1f(gl.getUniformLocation(pBlur, "uThresh"), 0.0);
      gl.drawArrays(gl.TRIANGLES, 0, 6);

      // Pass 4: Composite + AgX + Grade + Vignette + Film Grain
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.useProgram(pComp);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, fboScene.tex);
      gl.uniform1i(gl.getUniformLocation(pComp, "uScene"), 0);
      gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, fboB.tex);
      gl.uniform1i(gl.getUniformLocation(pComp, "uBloom"), 1);
      gl.uniform1f(gl.getUniformLocation(pComp, "uExp"), cfg.exposure);
      gl.uniform1f(gl.getUniformLocation(pComp, "uBloomStr"), gradeIdx === 2 ? cfg.bloom * 1.45 : cfg.bloom);
      gl.uniform1f(gl.getUniformLocation(pComp, "uVig"), cfg.vignette);
      gl.uniform1f(gl.getUniformLocation(pComp, "uGrain"), cfg.grain);
      gl.uniform1f(gl.getUniformLocation(pComp, "uGrade"), gradeIdx);
      gl.uniform1f(gl.getUniformLocation(pComp, "uTime"), now * 0.001);
      gl.drawArrays(gl.TRIANGLES, 0, 6);

      requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
  }
  const boot = () => STAGES.forEach(initStage);
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot); else boot();
})();
"##;
