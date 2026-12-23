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
    glow_expr: Option<String>,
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
                decls.push("width:100%;max-width:1180px;margin:0 auto;display:flex;flex-direction:column;justify-content:center".into());
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<section class=\"{cls}\"{id_attr}>{body}</section>")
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
                decls.push("display:flex;flex-direction:column;box-shadow:0 16px 48px rgba(0,0,0,0.28)".into());
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<article class=\"{cls}\">{body}</article>")
            }
            "heading" => {
                self.heading_count += 1;
                let tag = if self.heading_count == 1 { "h1" } else { "h2" };
                decls.push("line-height:1.06;letter-spacing:-0.03em;margin:0;text-shadow:0 4px 28px rgba(0,0,0,0.45)".into());
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or(""));
                if let Some((id, expr)) = maybe_bind {
                    data_id_attr = format!(" data-sc-id=\"{id}\"");
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<{tag} class=\"{cls}\"{data_id_attr}>{html_text}</{tag}>")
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
                decls.push("display:inline-flex;align-items:center;justify-content:center;cursor:pointer;font-family:inherit;font-size:13.5px;font-weight:700;user-select:none;white-space:nowrap;pointer-events:auto".into());
                if self.prop(node, "border").is_none() {
                    decls.push("border:1px solid transparent".into());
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
                    glow_expr: self.prop(node, "glow").map(|e| self.expr_to_js(e, false)),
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
                        }
                        _ => {}
                    }
                }

                let hud = if fullscreen {
                    "<div class=\"sc-hud\" data-sc-hud=\"1\"><span class=\"sc-hud-dot\"></span><span data-sc-hud-text=\"1\">STUDIO · PROCEDURAL CAR</span></div><div class=\"sc-drop\" data-sc-drop=\"1\">Отпусти .glb модель из Blender / Blender MCP</div>"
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
                let init_val = self.states.iter().find(|(k, _)| k == trimmed).map(|(_, v)| v.as_str()).unwrap_or("0");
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
        ".sc-canvas{position:relative;z-index:2;width:100%;height:100%;display:block;cursor:grab;touch-action:none}.sc-canvas:active{cursor:grabbing}.sc-stage-glow{position:absolute;inset:12%;border-radius:999px;filter:blur(72px);opacity:.34;z-index:1;transition:background-color .55s ease;pointer-events:none}.sc-stage-hint{position:absolute;bottom:14px;right:18px;z-index:3;font-size:11px;letter-spacing:.08em;text-transform:uppercase;color:rgba(244,247,252,.42);pointer-events:none}.sc-hud{position:fixed;top:24px;right:28px;z-index:25;display:flex;align-items:center;gap:8px;padding:7px 13px;border-radius:999px;background:rgba(10,14,22,.56);border:1px solid rgba(255,255,255,.12);backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);font-size:11px;font-weight:700;letter-spacing:.08em;color:#d6e0f0;pointer-events:none}.sc-hud-dot{width:7px;height:7px;border-radius:99px;background:#5EEAD4;box-shadow:0 0 12px #5EEAD4}.sc-drop{position:fixed;inset:18px;z-index:50;display:none;place-items:center;border:2px dashed #5EEAD4;border-radius:24px;background:rgba(7,12,20,.78);backdrop-filter:blur(14px);font-size:20px;font-weight:700;color:#5EEAD4;pointer-events:none}.sc-drop.active{display:grid}.sc-swatches{display:inline-flex;align-items:center;gap:7px;padding:0 6px}.sc-swatch{width:24px;height:24px;border-radius:999px;border:2px solid rgba(255,255,255,.22);cursor:pointer;transition:transform .25s cubic-bezier(.2,1.4,.3,1),box-shadow .25s ease;padding:0}.sc-swatch:hover{transform:scale(1.16)}.sc-swatch.active{border-color:#fff;transform:scale(1.14);box-shadow:0 0 0 3px rgba(255,255,255,.16)}.sc-file-btn{display:inline-flex;align-items:center;padding:9px 14px;border-radius:12px;background:rgba(94,234,212,.14);border:1px solid rgba(94,234,212,.38);color:#5EEAD4;font-size:13.5px;font-weight:700;cursor:pointer;transition:transform .25s cubic-bezier(.2,1.4,.3,1),background .2s ease;white-space:nowrap}.sc-file-btn:hover{transform:scale(1.04);background:rgba(94,234,212,.22)}"
    } else {
        ""
    };

    let css = format!(
        "*,*::before,*::after{{box-sizing:border-box}}html{{scroll-behavior:smooth;background:{bg};color:{fg};font-family:{font}}}body{{margin:0;min-height:100vh;{body_extra}background:{bg};-webkit-font-smoothing:antialiased}}.sc-root{{display:flex;flex-direction:column}}{stage_css}\n{}\n@media(prefers-reduced-motion:reduce){{*,*::before,*::after{{animation-duration:.01ms!important;transition-duration:.01ms!important}}}}\n",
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
                format!(
                    "{{id:\"{id}\",fullscreen:{fs},mesh:\"{mesh}\",fov:{fov},cam:[{cx},{cy},{cz}],intensity:{li},exposure:{ex},bloom:{bl},vignette:{vg},grain:{gr},stiffness:{ks},damping:{kd},rotY:(S,SIG)=>({ry}),rotX:(S,SIG)=>({rx}),scale:(S,SIG)=>({sc}),color:(S,SIG)=>({cl}),variant:{vf},paint:{pf},lights:{lf},spinning:{sf},grade:(S,SIG)=>({gd})}}",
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
  // Extrude 2D profile (array of [z,y]) along X from -halfW to +halfW with outward-guaranteed normals
  function pushExtrudeProfile(pos,nrm,col,mat,pts,halfW,color,m,capColor,capM,taperTop=0,yMinTaper=0.55) {
    const wAt = (y) => y > yMinTaper ? halfW * (1 - taperTop * Math.min(1, (y - yMinTaper) / 0.65)) : halfW;
    const N = pts.length;
    const left = pts.map(([z,y]) => [-wAt(y), y, z]);
    const right = pts.map(([z,y]) => [wAt(y), y, z]);
    let cz=0, cy=0; for (const [z,y] of pts) { cz+=z; cy+=y; } cz/=N; cy/=N;
    const pushOutward = (a, b, c, outDir, cc, mm) => {
      const e1 = [b[0]-a[0],b[1]-a[1],b[2]-a[2]], e2 = [c[0]-a[0],c[1]-a[1],c[2]-a[2]];
      const nn = norm(cross(e1, e2));
      const dot = nn[0]*outDir[0] + nn[1]*outDir[1] + nn[2]*outDir[2];
      if (dot >= 0) pushTri(pos,nrm,col,mat,a,b,c,cc,mm);
      else pushTri(pos,nrm,col,mat,a,c,b,cc,mm);
    };
    // Side walls (oriented away from profile centroid)
    for (let i = 0; i < N; i++) {
      const j = (i + 1) % N;
      const midY = (pts[i][1] + pts[j][1]) * 0.5 - cy;
      const midZ = (pts[i][0] + pts[j][0]) * 0.5 - cz;
      const outDir = [0, midY, midZ];
      pushOutward(right[i], right[j], left[j], outDir, color, m);
      pushOutward(right[i], left[j], left[i], outDir, color, m);
    }
    // Fan caps (left = -X, right = +X)
    const cl=[-wAt(cy),cy,cz], cr=[wAt(cy),cy,cz];
    for (let i = 0; i < N; i++) {
      const j = (i + 1) % N;
      pushOutward(cr, right[i], right[j], [1,0,0], capColor||color, capM||m);
      pushOutward(cl, left[i], left[j], [-1,0,0], capColor||color, capM||m);
    }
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

    // Sculpted lower supercar body (side profile [z, y], +z = front)
    const lowerProfile = [
      [-2.18, 0.28], [-2.22, 0.56], [-2.08, 0.84], [-1.55, 0.90],
      [-0.60, 0.88], [0.65, 0.86], [1.48, 0.74], [2.10, 0.54],
      [2.26, 0.34], [2.12, 0.20], [-2.06, 0.20]
    ];
    pushExtrudeProfile(pos,nrm,col,mat,lowerProfile,0.92,paintRgb,bodyM,paintRgb,bodyM,0.08,0.62);

    // Sculpted fastback cabin greenhouse (dark tinted glass)
    const cabinProfile = [
      [-1.56, 0.86], [-1.18, 1.12], [-0.45, 1.24], [0.22, 1.22],
      [0.86, 0.84]
    ];
    pushExtrudeProfile(pos,nrm,col,mat,cabinProfile,0.74,glassC,glassM,glassC,glassM,0.22,0.84);

    // Painted roof panel flush on greenhouse (no protruding ledge)
    // Front aerodynamic carbon splitter
    pushBox(pos,nrm,col,mat,0,0.19,2.14,1.88,0.05,0.30,trimC,trimM,0);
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
  // Minimal self-contained GLB (glTF 2.0 binary) loader for Blender / Blender MCP exports
  function parseGlb(buffer) {
    const dv = new DataView(buffer);
    if (dv.getUint32(0, true) !== 0x46546C67) throw new Error("Not a valid .glb binary file");
    let offset = 12, json = null, bin = null;
    while (offset < buffer.byteLength) {
      const len = dv.getUint32(offset, true), type = dv.getUint32(offset + 4, true);
      const chunk = new Uint8Array(buffer, offset + 8, len);
      if (type === 0x4E4F534A) json = JSON.parse(new TextDecoder().decode(chunk));
      else if (type === 0x004E4942) bin = buffer.slice(offset + 8, offset + 8 + len);
      offset += 8 + len;
    }
    if (!json || !bin) throw new Error("GLB missing JSON or BIN chunk");
    const getAcc = (idx) => {
      const a = json.accessors[idx], bv = json.bufferViews[a.bufferView];
      const byteOff = (bv.byteOffset || 0) + (a.byteOffset || 0);
      const comps = { SCALAR:1, VEC2:2, VEC3:3, VEC4:4 }[a.type] || 1;
      const count = a.count * comps;
      if (a.componentType === 5126) return new Float32Array(bin, byteOff, count);
      if (a.componentType === 5123) return new Uint16Array(bin, byteOff, count);
      if (a.componentType === 5125) return new Uint32Array(bin, byteOff, count);
      return new Uint8Array(bin, byteOff, count);
    };
    const pos=[], nrm=[], col=[], mat=[];
    let minX=1e9,minY=1e9,minZ=1e9,maxX=-1e9,maxY=-1e9,maxZ=-1e9;
    const rawMeshes = [];
    for (const mesh of (json.meshes || [])) {
      for (const p of (mesh.primitives || [])) {
        if (p.attributes.POSITION === undefined) continue;
        const P = getAcc(p.attributes.POSITION);
        const N = p.attributes.NORMAL !== undefined ? getAcc(p.attributes.NORMAL) : null;
        const I = p.indices !== undefined ? getAcc(p.indices) : null;
        const mc = p.material !== undefined && json.materials ? json.materials[p.material] : null;
        const pbr = (mc && mc.pbrMetallicRoughness) || {};
        const bc = pbr.baseColorFactor ? pbr.baseColorFactor.slice(0,3) : [0.78,0.82,0.88];
        const mm = [pbr.metallicFactor ?? 0.65, pbr.roughnessFactor ?? 0.25, mc && mc.emissiveFactor ? Math.max(...mc.emissiveFactor)*2.2 : 0];
        const count = I ? I.length : P.length / 3;
        for (let i = 0; i < count; i += 3) {
          const i0 = I ? I[i] : i, i1 = I ? I[i+1] : i+1, i2 = I ? I[i+2] : i+2;
          const a = [P[i0*3],P[i0*3+1],P[i0*3+2]], b = [P[i1*3],P[i1*3+1],P[i1*3+2]], c = [P[i2*3],P[i2*3+1],P[i2*3+2]];
          for (const v of [a,b,c]) { minX=Math.min(minX,v[0]);minY=Math.min(minY,v[1]);minZ=Math.min(minZ,v[2]);maxX=Math.max(maxX,v[0]);maxY=Math.max(maxY,v[1]);maxZ=Math.max(maxZ,v[2]); }
          const na = N ? [N[i0*3],N[i0*3+1],N[i0*3+2]] : null;
          rawMeshes.push([a,b,c,na,N?[N[i1*3],N[i1*3+1],N[i1*3+2]]:null,N?[N[i2*3],N[i2*3+1],N[i2*3+2]]:null,bc,mm]);
        }
      }
    }
    const cx=(minX+maxX)/2, cz=(minZ+maxZ)/2, size=Math.max(maxX-minX,maxY-minY,maxZ-minZ)||1, sc=3.8/size;
    for (const [a,b,c,na,nb,nc,bc,mm] of rawMeshes) {
      const xa=[(a[0]-cx)*sc,(a[1]-minY)*sc,(a[2]-cz)*sc];
      const xb=[(b[0]-cx)*sc,(b[1]-minY)*sc,(b[2]-cz)*sc];
      const xc=[(c[0]-cx)*sc,(c[1]-minY)*sc,(c[2]-cz)*sc];
      if (na && nb && nc) pushTriSmooth(pos,nrm,col,mat,xa,xb,xc,na,nb,nc,bc,mm);
      else pushTri(pos,nrm,col,mat,xa,xb,xc,bc,mm);
    }
    return { pos:new Float32Array(pos), nrm:new Float32Array(nrm), col:new Float32Array(col), mat:new Float32Array(mat), count:pos.length/3 };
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
    in vec3 aPos; in vec3 aNrm; in vec3 aCol; in vec3 aMat;
    uniform mat4 uVP; uniform mat4 uModel;
    out vec3 vWPos; out vec3 vNrm; out vec3 vCol; out vec3 vMat;
    void main() {
      vec4 wp = uModel * vec4(aPos, 1.0);
      vWPos = wp.xyz;
      vNrm = normalize(mat3(uModel) * aNrm);
      vCol = aCol; vMat = aMat;
      gl_Position = uVP * wp;
    }`;
  const SCENE_FS = `#version 300 es
    precision highp float;
    in vec3 vWPos; in vec3 vNrm; in vec3 vCol; in vec3 vMat;
    uniform vec3 uCamPos; uniform float uInt; uniform vec3 uAccent;
    uniform float uIsFloor; uniform float uLightsOn; uniform float uGrade;
    out vec4 frag;
    // Analytic Studio / Night-City IBL environment for clearcoat reflections
    vec3 sampleEnv(vec3 R, float rough) {
      float up = clamp(R.y * 0.5 + 0.5, 0.0, 1.0);
      vec3 skyTop = uGrade > 1.5 && uGrade < 2.5 ? vec3(0.08, 0.04, 0.22) : vec3(0.05, 0.08, 0.14);
      vec3 hor = uGrade > 1.5 && uGrade < 2.5 ? vec3(0.28, 0.08, 0.42) : vec3(0.14, 0.18, 0.26);
      vec3 base = mix(hor, skyTop, pow(up, 0.7));
      // Overhead softbox studio strips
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
      vec3 R = reflect(-V, N);
      float metal = vMat.x, rough = clamp(vMat.y, 0.04, 1.0), emissive = vMat.z;
      if (uIsFloor > 0.5) {
        float dist = length(vWPos.xz);
        float gx = abs(fract(vWPos.x * 1.0) - 0.5);
        float gz = abs(fract(vWPos.z * 1.0) - 0.5);
        float grid = (1.0 - smoothstep(0.0, 0.025, min(gx, gz))) * exp(-dist * 0.18) * 0.28;
        float shadow = smoothstep(0.8, 2.65, length(vec2(vWPos.x * 1.35, vWPos.z * 0.78)));
        float refl = pow(1.0 - max(dot(N, V), 0.0), 3.0) * 0.55 + 0.12;
        vec3 env = sampleEnv(R, 0.25) * refl * 0.6;
        // Headlight beams projected onto floor ahead of car (+Z)
        float beamF = uLightsOn * exp(-pow((vWPos.z - 4.4) * 0.42, 2.0)) * (exp(-pow((abs(vWPos.x) - 0.66) * 1.35, 2.0))) * smoothstep(1.8, 2.7, vWPos.z);
        float tailG = uLightsOn * exp(-pow((vWPos.z + 2.9) * 0.85, 2.0)) * exp(-pow(vWPos.x * 0.68, 2.0)) * 0.55;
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
      vec3 F0 = mix(vec3(0.04), vCol, metal);
      vec3 F = F0 + (1.0 - F0) * fres;
      vec3 diff = vCol * (1.0 - metal * 0.75) * (0.16 + d1 * 0.92 + d2);
      vec3 spec = env * F * mix(1.25, 0.25, rough);
      float clearcoat = fres * 0.35 * (1.0 - rough) + pow(max(dot(N, normalize(L1 + V)), 0.0), 110.0) * (1.0 - rough) * 0.95;
      vec3 col = (diff + spec * 0.72 + vec3(clearcoat)) * uInt + vCol * emissive;
      frag = vec4(col, 1.0);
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

    const makeMeshVao = (m) => {
      const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
      const put = (data, name, sz) => {
        const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
        const loc = gl.getAttribLocation(pScene, name); gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, sz, gl.FLOAT, false, 0, 0);
      };
      put(m.pos,"aPos",3); put(m.nrm,"aNrm",3); put(m.col,"aCol",3); put(m.mat,"aMat",3);
      return { vao, count: m.count };
    };
    const quadVao = gl.createVertexArray(); gl.bindVertexArray(quadVao);
    const qBuf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, qBuf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1,1,-1,-1,1,-1,1,1,-1,1,1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);

    const floorMesh = makeMeshVao(makeFloor());
    let heroMesh = null, builtKey = "", customGlb = null, customName = "";

    const loadGlbFile = async (file) => {
      try {
        const buf = await file.arrayBuffer();
        const parsed = parseGlb(buf);
        customGlb = makeMeshVao(parsed);
        customName = file.name;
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
      if (hudTxt) hudTxt.textContent = `${GRADES[gradeIdx]} · ${customName ? "GLB: " + customName : cfg.mesh.toUpperCase()}`;

      if (!customGlb) {
        const key = `${cfg.mesh}:${paintHex}:${lightsOn}`;
        if (key !== builtKey) {
          builtKey = key;
          heroMesh = makeMeshVao(makeCar(rgb, lightsOn > 0.5));
        }
      } else {
        heroMesh = customGlb;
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
      gl.uniform1f(gl.getUniformLocation(pScene, "uGrade"), gradeIdx);

      // Draw reflective showroom floor
      gl.uniformMatrix4fv(gl.getUniformLocation(pScene, "uModel"), false, mat4RotY(0));
      gl.uniform1f(gl.getUniformLocation(pScene, "uIsFloor"), 1.0);
      gl.bindVertexArray(floorMesh.vao); gl.drawArrays(gl.TRIANGLES, 0, floorMesh.count);

      // Draw hero car / Blender .glb
      gl.uniform1f(gl.getUniformLocation(pScene, "uIsFloor"), 0.0);
      gl.bindVertexArray(heroMesh.vao); gl.drawArrays(gl.TRIANGLES, 0, heroMesh.count);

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
