use crate::runtimes::{MINI3D_RUNTIME_JS, SHADER_RUNTIME_JS, STAGE_RUNTIME_JS, UI_RUNTIME_JS};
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
    pub stage_js_bytes: usize,
    pub mini3d_bytes: usize,
    pub shader_bytes: usize,
    pub stage_count: usize,
    pub page_count: usize,
    pub mini3d_count: usize,
    pub shader_count: usize,
}

struct PartRule {
    name: String,
    color_expr: Option<String>,
    metal_expr: Option<String>,
    rough_expr: Option<String>,
    emissive_expr: Option<String>,
    visible_expr: Option<String>,
    follow: Option<String>,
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
    follow: Option<String>,
    map_url: Option<String>,
    rough_map_url: Option<String>,
    bump_map_url: Option<String>,
    bump_scale: f64,
    radius: f64,
    coils: f64,
    orbit: f64,
    only_hero: bool,
    cap_map_url: Option<String>,
    ribbon_width: f64,
}

struct ShaderSpec {
    id: String,
    frag: String,
    speed: f64,
    alpha: bool,
    color_expr: String,
}

struct StageSpec {
    id: String,
    fullscreen: bool,
    backdrop: bool,
    alpha: bool,
    env_mode: u8, // 0=dark/studio, 1=light/softbox
    idle_float: bool,
    tilt_amt: f64,
    instances: u32,
    mesh: String,
    rot_y_expr: String,
    rot_x_expr: String,
    scale_expr: String,
    color_expr: String,
    variant_expr: Option<String>,
    paint_expr: Option<String>,
    lights_expr: Option<String>,
    spin_expr: Option<String>,
    explode_expr: Option<String>,
    model_url: Option<String>,
    fit_auto: bool,
    stiffness: f64,
    damping: f64,
    fov: f64,
    cam_pos: [f64; 3],
    cam_target: [f64; 3],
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
    attr: &'static str, // "text" | "bg" | "color" | "glow" | "show"
    expr: String,
}

struct MotionKeyframe {
    pct: f64,
    props: Vec<(String, f64)>,
}

struct MotionSpec {
    name: String,
    target: String,
    trigger: String, // "timer" | "scroll" | "click" | "auto"
    scroll_section: Option<String>,
    duration: f64,
    loop_anim: bool,
    pingpong: bool,
    frames: Vec<MotionKeyframe>,
}

struct FormSpec {
    id: String,
    action: String,
    method: String,
    format: String,
    headers_json: String,
    reset: bool,
    state_prefix: Option<String>,
    track_name: Option<String>,
    body_js: String,
    success_js: String,
    error_js: String,
}

struct Codegen<'a> {
    theme: HashMap<String, String>,
    states: Vec<(String, String)>,
    state_names: std::collections::HashSet<String>,
    for_sources: Vec<String>,
    rel_prefix: String,
    lang: String,
    next_id: usize,
    heading_count: usize,
    has_fullscreen_stage: bool,
    mini3d_count: usize,
    css_rules: Vec<String>,
    handlers: Vec<(String, String)>,
    submit_handlers: Vec<FormSpec>,
    close_handlers: Vec<(String, String)>,
    for_alias: Option<String>,
    bindings: Vec<Binding>,
    stages: Vec<StageSpec>,
    shaders: Vec<ShaderSpec>,
    motions: Vec<MotionSpec>,
    _program: &'a Program,
}

impl<'a> Codegen<'a> {
    fn new(program: &'a Program, lang: String) -> Self {
        let mut theme = HashMap::new();
        // Optional theme preset (`preset: "auto" | "light" | "minimal" | "corporate" | "editorial" | "bootstrap" | "dark"`)
        let preset_name = program.theme.iter().find(|p| p.name == "preset").and_then(|p| match &p.value {
            Expr::Str(s) => Some(s.as_str()),
            Expr::Ident(s) => Some(s.as_str()),
            _ => None,
        });
        if let Some(pn) = preset_name {
            let defaults: &[(&str, &str)] = match pn {
                "auto" | "light" | "minimal" => &[
                    ("bg", "#FFFFFF"),
                    ("surface", "#F8FAFC"),
                    ("border", "#E2E8F0"),
                    ("fg", "#0F172A"),
                    ("muted", "#64748B"),
                    ("accent", "#2563EB"),
                    ("font", "\"Inter\", system-ui, -apple-system, sans-serif"),
                ],
                "corporate" | "bootstrap" => &[
                    ("bg", "#FFFFFF"),
                    ("surface", "#F8F9FA"),
                    ("border", "#DEE2E6"),
                    ("fg", "#212529"),
                    ("muted", "#6C757D"),
                    ("accent", "#0D6EFD"),
                    ("font", "\"Inter\", system-ui, -apple-system, sans-serif"),
                ],
                "editorial" => &[
                    ("bg", "#FAF9F6"),
                    ("surface", "#FFFFFF"),
                    ("border", "#E7E5E4"),
                    ("fg", "#1C1917"),
                    ("muted", "#57534E"),
                    ("accent", "#0F766E"),
                    ("font", "\"Georgia\", \"Inter\", serif"),
                ],
                _ => &[
                    ("bg", "#070A12"),
                    ("surface", "rgba(14, 20, 34, 0.82)"),
                    ("border", "rgba(255, 255, 255, 0.12)"),
                    ("fg", "#F5F8FF"),
                    ("muted", "#9AA6BF"),
                    ("accent", "#38BDF8"),
                    ("font", "\"Inter\", system-ui, sans-serif"),
                ],
            };
            for (k, v) in defaults {
                theme.insert((*k).to_string(), (*v).to_string());
            }
        }
        for p in &program.theme {
            if p.name == "preset" { continue; }
            theme.insert(p.name.clone(), expr_to_static_css(&p.value));
        }
        Self {
            theme,
            states: Vec::new(),
            state_names: std::collections::HashSet::new(),
            for_sources: Vec::new(),
            rel_prefix: String::new(),
            lang,
            next_id: 0,
            heading_count: 0,
            has_fullscreen_stage: false,
            mini3d_count: 0,
            css_rules: Vec::new(),
            handlers: Vec::new(),
            submit_handlers: Vec::new(),
            close_handlers: Vec::new(),
            for_alias: None,
            bindings: Vec::new(),
            stages: Vec::new(),
            shaders: Vec::new(),
            motions: Vec::new(),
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

    fn is_light(&self) -> bool {
        is_light_hex(&self.theme_get("bg", "#07090F"))
    }

    fn has_use(&self, name: &str) -> bool {
        self._program.uses.iter().any(|u| u.source.eq_ignore_ascii_case(name))
    }

    fn inject_user_class(&self, node: &Node, mut html: String) -> String {
        if html.is_empty() { return html; }
        let user_cls = match self.prop(node, "class") {
            Some(Expr::Str(s)) => s.trim(),
            _ => return html,
        };
        if user_cls.is_empty() { return html; }
        let esc = html_escape(user_cls);
        // For form controls wrapped in <label>, attach Bootstrap/Tailwind classes (e.g. `form-control`) to the inner control!
        let target_marker = match node.kind.as_str() {
            "input" => Some("<input "),
            "textarea" => Some("<textarea "),
            "select" => Some("<select "),
            _ => None,
        };
        if let Some(marker) = target_marker
            && let Some(mpos) = html.find(marker) {
                let tail = &html[mpos..];
                if let Some(rel_cls) = tail.find("class=\"") {
                    let insert_at = mpos + rel_cls + 7;
                    html.insert_str(insert_at, &format!("{esc} "));
                    return html;
                } else if let Some(rel_gt) = tail.find('>') {
                    html.insert_str(mpos + rel_gt, &format!(" class=\"{esc}\""));
                    return html;
                }
            }
        if let Some(pos) = html.find("class=\"") {
            let insert_at = pos + 7;
            html.insert_str(insert_at, &format!("{esc} "));
        } else if let Some(gt) = html.find('>') {
            html.insert_str(gt, &format!(" class=\"{esc}\""));
        }
        html
    }

    fn render_node(&mut self, node: &Node) -> String {
        let rendered = self.render_node_inner(node);
        self.inject_user_class(node, rendered)
    }

    fn render_node_inner(&mut self, node: &Node) -> String {
        let cls = self.fresh_id("sc");
        let mut decls: Vec<String> = Vec::new();
        let mut extra_css = String::new();
        let mut data_id_attr = String::new();

        let mut transition_props: Vec<&str> = Vec::new();
        let mut motion_curve = "cubic-bezier(0.22, 1.32, 0.36, 1)".to_string();
        let mut motion_ms = 420u32;
        if let Some(Expr::Call(name, args)) = self.prop(node, "motion")
            && name == "spring" {
                let stiffness = prop_num(args, "stiffness").unwrap_or(300.0);
                let damping = prop_num(args, "damping").unwrap_or(24.0);
                let ratio = (damping / (2.0 * stiffness.sqrt())).clamp(0.3, 1.2);
                let overshoot = (1.55 - ratio * 0.72).clamp(1.0, 1.48);
                motion_curve = format!("cubic-bezier(0.2, {overshoot:.2}, 0.32, 1)");
                motion_ms = ((16000.0 / stiffness.max(60.0)).sqrt() * 34.0).clamp(200.0, 600.0) as u32;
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
        if let Some(p) = self.prop(node, "width")
            && !matches!(p, Expr::Ident(s) if s == "full") {
                decls.push(format!("width:{};flex-shrink:0", self.css_val(p, "px")));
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
            if self.is_dynamic(p) {
                let id = self.ensure_id(&mut data_id_attr);
                let js_expr = self.expr_to_js(p, false);
                self.bindings.push(Binding { id, attr: "color", expr: js_expr });
                transition_props.push("color");
            }
            let cval = self.css_static_or_fallback(p);
            if node.kind == "divider" {
                decls.push(format!("border-top-color:{cval}"));
            } else {
                decls.push(format!("color:{cval}"));
            }
        }
        if let Some(p) = self.prop(node, "bg") {
            if self.is_dynamic(p) {
                let id = self.ensure_id(&mut data_id_attr);
                let js_expr = self.expr_to_js(p, false);
                self.bindings.push(Binding { id, attr: "bg", expr: js_expr });
                transition_props.push("background-color");
            }
            let bgval = self.css_bg_val(p);
            decls.push(format!("background:{bgval}"));
        }
        if let Some(p) = self.prop(node, "show") {
            let id = self.ensure_id(&mut data_id_attr);
            let js_expr = self.expr_to_js(p, false);
            self.bindings.push(Binding { id, attr: "show", expr: js_expr });
            if self.is_initially_false(p) {
                data_id_attr.push_str(" hidden");
            }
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
                "heading" | "text" | "link" => decls.push(format!("text-align:{a}")),
                _ => {
                    let mapped = match a.as_str() {
                        "center" => "center",
                        "end" | "right" => "flex-end",
                        "stretch" => "stretch",
                        _ => "flex-start",
                    };
                    decls.push(format!("align-items:{mapped}"));
                }
            }
        }
        if let Some(p) = self.prop(node, "justify") {
            let j = self.css_val(p, "");
            let mapped = match j.as_str() {
                "between" => "space-between",
                "around" => "space-around",
                "evenly" => "space-evenly",
                "center" => "center",
                "end" | "right" => "flex-end",
                _ => "flex-start",
            };
            decls.push(format!("justify-content:{mapped}"));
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
            "motion" => {
                let mname = node.label.clone().unwrap_or_else(|| "motion".into());
                let target = match self.prop(node, "target") {
                    Some(Expr::Str(s)) => s.clone(),
                    Some(Expr::Ident(s)) => s.clone(),
                    _ => "h1".into(),
                };
                let (trigger, scroll_section) = match self.prop(node, "trigger") {
                    Some(Expr::Call(fn_name, args)) if fn_name == "scroll" => {
                        let sec = args.first().and_then(|a| match &a.value {
                            Expr::Str(s) | Expr::Ident(s) => Some(s.clone()),
                            _ => None,
                        });
                        ("scroll".into(), sec)
                    }
                    Some(Expr::Ident(s)) => (s.clone(), None),
                    Some(Expr::Str(s)) => (s.clone(), None),
                    _ => ("timer".into(), None),
                };
                let duration = self.prop(node, "duration").and_then(expr_num).unwrap_or(4000.0).max(100.0);
                let loop_anim = match self.prop(node, "loop") {
                    Some(Expr::Bool(b)) => *b,
                    _ => trigger == "timer" || trigger == "auto",
                };
                let pingpong = matches!(self.prop(node, "pingpong"), Some(Expr::Bool(true)));
                let mut frames = Vec::new();
                for ch in &node.children {
                    if ch.kind == "at" {
                        let pct_raw = ch.label.as_deref().unwrap_or("0").trim_end_matches('%');
                        let pct = pct_raw.parse::<f64>().unwrap_or(0.0).clamp(0.0, 100.0) / 100.0;
                        let mut kprops = Vec::new();
                        for p in &ch.props {
                            if let Some(v) = expr_num(&p.value) {
                                kprops.push((p.name.clone(), v));
                            }
                        }
                        frames.push(MotionKeyframe { pct, props: kprops });
                    }
                }
                frames.sort_by(|a, b| a.pct.partial_cmp(&b.pct).unwrap_or(std::cmp::Ordering::Equal));
                self.motions.push(MotionSpec { name: mname, target, trigger, scroll_section, duration, loop_anim, pingpong, frames });
                String::new()
            }
            "section" => {
                let id_attr = node.label.as_deref().map(|l| format!(" id=\"{}\"", html_escape(l))).unwrap_or_default();
                let mut mot = self.motion_attrs(node);
                let is_full = matches!(self.prop(node, "full"), Some(Expr::Bool(true)))
                    || matches!(self.prop(node, "width"), Some(Expr::Ident(s)) if s == "full")
                    || matches!(self.prop(node, "maxWidth"), Some(Expr::Ident(s)) if s == "none" || s == "full")
                    || matches!(self.prop(node, "maxWidth"), Some(Expr::Str(s)) if s == "none" || s == "100%");
                let is_pin = matches!(self.prop(node, "pin"), Some(Expr::Bool(true)));
                let is_horiz = matches!(self.prop(node, "horizontal"), Some(Expr::Bool(true)));
                let reveal = match self.prop(node, "reveal") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => Some(s.clone()),
                    _ => None,
                };
                if let Some(rv) = &reveal {
                    mot.push_str(&format!(" data-sc-reveal=\"{}\"", html_escape(rv)));
                }
                if let Some(Expr::Str(ht) | Expr::Ident(ht)) = self.prop(node, "theme")
                    && (ht == "light" || ht == "dark") {
                        mot.push_str(&format!(" data-sc-hdr-theme=\"{ht}\""));
                    }
                let mut sdecls = vec!["width:100%".to_string(), "margin:0 auto".to_string(), "display:flex".to_string(), "flex-direction:column".to_string(), "justify-content:center".to_string(), "position:relative".to_string()];
                let layer_z = match self.prop(node, "layer") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "behind" || s == "back" => "0",
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "front" || s == "top" => "3",
                    _ => "2",
                };
                sdecls.push(format!("z-index:{layer_z}"));
                match self.prop(node, "divider") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "diagonal" => {
                        extra_css.push_str(&format!(".{cls}::before{{content:'';position:absolute;left:0;right:0;top:0;height:4vw;background:inherit;clip-path:polygon(0 100%,100% 0,100% 100%);transform:translateY(-99%);pointer-events:none;z-index:0}}"));
                    }
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "chevron" => {
                        extra_css.push_str(&format!(".{cls}::before{{content:'';position:absolute;left:0;right:0;top:0;height:3.5vw;background:inherit;clip-path:polygon(0 0,50% 100%,100% 0,100% 100%,0 100%);transform:translateY(-99%);pointer-events:none;z-index:0}}"));
                    }
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "wave" => {
                        extra_css.push_str(&format!(".{cls}::before{{content:'';position:absolute;left:0;right:0;top:0;height:clamp(28px,4.5vw,56px);background:inherit;-webkit-mask:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1440 120' preserveAspectRatio='none'%3E%3Cpath fill='%23000' d='M0,64 C240,120 480,0 720,56 C960,112 1200,12 1440,60 L1440,120 L0,120 Z'/%3E%3C/svg%3E\") center/100% 100% no-repeat;mask:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1440 120' preserveAspectRatio='none'%3E%3Cpath fill='%23000' d='M0,64 C240,120 480,0 720,56 C960,112 1200,12 1440,60 L1440,120 L0,120 Z'/%3E%3C/svg%3E\") center/100% 100% no-repeat;transform:translateY(-99%);pointer-events:none;z-index:0}}"));
                    }
                    _ => {}
                }
                if matches!(self.prop(node, "compact"), Some(Expr::Bool(true))) {
                    sdecls.push("padding-block:clamp(24px,3vw,42px);gap:clamp(14px,1.6vw,22px)".to_string());
                }
                if let Some(mh) = self.prop(node, "maxHeight") {
                    sdecls.push(format!("max-height:{}", self.css_val(mh, "px")));
                }
                if self.prop(node, "maxWidth").is_none() && !is_full {
                    sdecls.push("max-width:1180px".to_string());
                } else if is_full && self.prop(node, "maxWidth").is_none() {
                    sdecls.push("max-width:none".to_string());
                }
                sdecls.extend(decls);
                let body = self.render_children(node);
                if is_pin {
                    let pin_h = self.prop(node, "pinHeight").map(|e| self.css_val(e, "vh")).unwrap_or_else(|| "220vh".into());
                    let pin_cls = format!("{cls}-pin");
                    let inner_cls = format!("{cls}-in");
                    let h_attr = if is_horiz { " data-sc-horiz=\"1\"" } else { "" };
                    let track_cls = format!("{cls}-tr");
                    self.css_rules.push(format!(
                        ".{pin_cls}{{position:relative;z-index:{layer_z};width:100%;min-height:{pin_h};--sc-pin-p:0}}.{inner_cls}{{position:sticky;top:0;width:100%;height:100vh;overflow:hidden;display:flex;align-items:center}}.{cls}{{{};position:relative;z-index:{layer_z}}}{extra_css}",
                        sdecls.join(";")
                    ));
                    if is_horiz {
                        self.css_rules.push(format!(".{track_cls}{{display:flex;flex-wrap:nowrap;align-items:center;gap:28px;width:max-content;will-change:transform}}"));
                        format!("<div class=\"{pin_cls}\" data-sc-pin=\"1\"{id_attr}><div class=\"{inner_cls}\"><section class=\"{cls}\"{data_id_attr}{mot}><div class=\"{track_cls}\"{h_attr}>{body}</div></section></div></div>")
                    } else {
                        format!("<div class=\"{pin_cls}\" data-sc-pin=\"1\"{id_attr}><div class=\"{inner_cls}\"><section class=\"{cls}\"{data_id_attr}{mot}>{body}</section></div></div>")
                    }
                } else {
                    self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", sdecls.join(";")));
                    format!("<section class=\"{cls}\"{id_attr}{data_id_attr}{mot}>{body}</section>")
                }
            }
            "header" => {
                let id_attr = node.label.as_deref().map(|l| format!(" id=\"{}\"", html_escape(l))).unwrap_or_default();
                let mot = self.motion_attrs(node);
                let mut hdecls = vec![
                    "width:100%".to_string(),
                    "display:flex".to_string(),
                    "flex-direction:row".to_string(),
                    "align-items:center".to_string(),
                    "justify-content:space-between".to_string(),
                    "flex-wrap:wrap".to_string(),
                    "z-index:40".to_string(),
                ];
                let is_floating = matches!(self.prop(node, "floating"), Some(Expr::Bool(true)));
                if is_floating {
                    hdecls.clear();
                    hdecls.extend([
                        "position:fixed".to_string(),
                        "top:16px".to_string(),
                        "left:50%".to_string(),
                        "transform:translateX(-50%)".to_string(),
                        "width:auto".to_string(),
                        "max-width:min(94vw,980px)".to_string(),
                        "display:inline-flex".to_string(),
                        "flex-direction:row".to_string(),
                        "align-items:center".to_string(),
                        "justify-content:center".to_string(),
                        "flex-wrap:nowrap".to_string(),
                        "overflow-x:auto".to_string(),
                        "scrollbar-width:none".to_string(),
                        "gap:12px".to_string(),
                        "padding:8px 16px".to_string(),
                        "border-radius:999px".to_string(),
                        "background:rgba(7,16,32,.72)".to_string(),
                        "color:#F8FAFC".to_string(),
                        "border:1px solid rgba(255,255,255,.16)".to_string(),
                        "backdrop-filter:blur(14px)".to_string(),
                        "-webkit-backdrop-filter:blur(14px)".to_string(),
                        "box-shadow:0 10px 30px rgba(2,6,23,.22)".to_string(),
                        "transition:background .22s ease,color .22s ease,border-color .22s ease".to_string(),
                        "z-index:50".to_string(),
                    ]);
                    extra_css.push_str(&format!(
                        ".{cls}[data-hdr-theme=light]{{background:rgba(255,255,255,.84)!important;color:#0F172A!important;border-color:rgba(15,23,42,.12)!important;box-shadow:0 10px 28px rgba(15,23,42,.10)!important}}.{cls}[data-hdr-theme=light] a,.{cls}[data-hdr-theme=light] .sc-chapter{{color:inherit}}.{cls}[data-hdr-theme=light] a.is-active,.{cls}[data-hdr-theme=light] nav a.is-active{{background:rgba(15,23,42,.08)}}.{cls}[data-hdr-theme=light] a{{color:#0F172A!important}}.{cls}>*,.{cls} nav,.{cls} nav>*{{white-space:nowrap;flex-shrink:0}}.{cls} nav{{flex-wrap:nowrap!important}}.{cls}::-webkit-scrollbar{{display:none}}"
                    ));
                } else {
                    match self.prop(node, "sticky") {
                        Some(Expr::Ident(s)) if s == "top" => hdecls.push("position:sticky;top:0".to_string()),
                        Some(Expr::Ident(s)) if s == "bottom" => hdecls.push("position:sticky;bottom:0".to_string()),
                        Some(Expr::Bool(true)) => hdecls.push("position:sticky;top:0".to_string()),
                        _ => {}
                    }
                }
                hdecls.extend(decls);
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", hdecls.join(";")));
                let hdr_cls = if is_floating { format!("{cls} sc-hdr-float") } else { cls.clone() };
                format!("<header class=\"{hdr_cls}\"{id_attr}{data_id_attr}{mot}>{body}</header>")
            }
            "nav" => {
                let mot = self.motion_attrs(node);
                let mut ndecls = vec!["display:flex".to_string(), "flex-direction:row".to_string(), "align-items:center".to_string(), "flex-wrap:wrap".to_string()];
                ndecls.extend(decls);
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", ndecls.join(";")));
                format!("<nav class=\"{cls}\"{data_id_attr}{mot}>{body}</nav>")
            }
            "footer" => {
                let id_attr = node.label.as_deref().map(|l| format!(" id=\"{}\"", html_escape(l))).unwrap_or_default();
                let mot = self.motion_attrs(node);
                let mut fdecls = vec!["width:100%".to_string(), "display:flex".to_string(), "flex-direction:column".to_string()];
                fdecls.extend(decls);
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", fdecls.join(";")));
                format!("<footer class=\"{cls}\"{id_attr}{data_id_attr}{mot}>{body}</footer>")
            }
            "divider" => {
                let mot = self.motion_attrs(node);
                let mut ddecls = vec!["width:100%".to_string(), "border:0".to_string(), "border-top:1px solid rgba(255,255,255,0.1)".to_string(), "margin:0".to_string()];
                ddecls.extend(decls);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", ddecls.join(";")));
                format!("<hr class=\"{cls}\"{data_id_attr}{mot}>")
            }
            "link" => {
                let mot = self.motion_attrs(node);
                let raw_href = match self.prop(node, "href") {
                    Some(Expr::Str(s)) => s.clone(),
                    Some(Expr::Ident(s)) => s.clone(),
                    _ => "#".into(),
                };
                let href = self.resolve_href(&raw_href);
                let target_attr = match self.prop(node, "target") {
                    Some(Expr::Ident(s)) if s == "blank" || s == "_blank" => " target=\"_blank\" rel=\"noopener noreferrer\"",
                    Some(Expr::Str(s)) if s == "blank" || s == "_blank" => " target=\"_blank\" rel=\"noopener noreferrer\"",
                    _ => "",
                };
                let is_btn = matches!(self.prop(node, "variant"), Some(Expr::Ident(s)) if s == "button");
                let is3d = self.is_3d(node);
                let mut ldecls = vec!["text-decoration:none".to_string(), "cursor:pointer".to_string(), "transition:opacity .18s ease,transform .18s cubic-bezier(.2,1.3,.3,1)".to_string()];
                if is_btn {
                    ldecls.push("display:inline-flex;align-items:center;justify-content:center;width:fit-content;font-weight:700;font-size:14px;white-space:nowrap".into());
                    if self.prop(node, "pad").is_none() { ldecls.push("padding:12px 22px".into()); }
                    if self.prop(node, "radius").is_none() { ldecls.push("border-radius:12px".into()); }
                } else {
                    ldecls.push("display:inline-flex;align-items:center;gap:6px;font-weight:500".into());
                    if self.prop(node, "color").is_none() && self.prop(node, "class").is_none() {
                        ldecls.push(format!("color:{}", self.theme_get("fg", "#F4F7FC")));
                    }
                }
                if is3d {
                    let depth = self.depth_px(node, 8);
                    let wall = make_slab_extrusion(depth, "#0b5c55", "#0e7d74");
                    ldecls.push(format!("transform:translateY(-2px);box-shadow:{wall}"));
                    extra_css.push_str(&format!(".{cls}:hover{{transform:translateY(-4px)}}.{cls}:active{{transform:translateY({}px)}}", (depth / 2).max(2)));
                } else {
                    extra_css.push_str(&format!(".{cls}:hover{{opacity:.84}}"));
                }
                ldecls.extend(decls);
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or("Link"));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                let track_attr = match self.prop(node, "track") {
                    Some(Expr::Str(s)) | Some(Expr::Ident(s)) => format!(" data-sc-track=\"{}\"", html_escape(s)),
                    _ => String::new(),
                };
                let btn_cls = if is_btn { " sc-link-btn" } else { "" };
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", ldecls.join(";")));
                format!("<a class=\"{cls}{btn_cls}\" href=\"{}\"{target_attr}{track_attr}{data_id_attr}{mot}>{html_text}</a>", html_escape(&href))
            }
            "list" => {
                let mot = self.motion_attrs(node);
                let mut ldecls = vec!["list-style:none".to_string(), "margin:0".to_string(), "padding:0".to_string(), "display:flex".to_string(), "flex-direction:column".to_string(), "gap:10px".to_string()];
                ldecls.extend(decls);
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", ldecls.join(";")));
                format!("<ul class=\"{cls}\"{data_id_attr}{mot}>{body}</ul>")
            }
            "item" => {
                let mot = self.motion_attrs(node);
                let icon_name = match self.prop(node, "icon") {
                    Some(Expr::Ident(s)) => s.as_str(),
                    Some(Expr::Str(s)) => s.as_str(),
                    _ => "check",
                };
                let accent = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" }));
                let svg = match icon_name {
                    "star" => format!("<svg class=\"sc-li-ico\" viewBox=\"0 0 20 20\" fill=\"{accent}\" aria-hidden=\"true\"><path d=\"M10 1.5l2.6 5.3 5.9.9-4.2 4.1 1 5.8L10 14.9 4.7 17.6l1-5.8-4.2-4.1 5.9-.9L10 1.5z\"/></svg>"),
                    "bolt" => format!("<svg class=\"sc-li-ico\" viewBox=\"0 0 20 20\" fill=\"{accent}\" aria-hidden=\"true\"><path d=\"M11 1L3 11h6l-1 8 8-10h-6l1-8z\"/></svg>"),
                    "shield" => format!("<svg class=\"sc-li-ico\" viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"{accent}\" stroke-width=\"1.8\" aria-hidden=\"true\"><path d=\"M10 2l7 3v5c0 4.2-3 7.2-7 8-4-.8-7-3.8-7-8V5l7-3z\"/></svg>"),
                    "dot" => format!("<span class=\"sc-li-dot\" style=\"background:{accent}\"></span>"),
                    _ => format!("<svg class=\"sc-li-ico\" viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"{accent}\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M4 10.5l4 4 8-9\"/></svg>"),
                };
                let mut idecls = vec!["display:flex".to_string(), "align-items:flex-start".to_string(), "gap:10px".to_string(), "line-height:1.45".to_string(), "font-size:14.5px".to_string()];
                idecls.extend(decls);
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or(""));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", idecls.join(";")));
                format!("<li class=\"{cls}\"{data_id_attr}{mot}>{svg}<span>{html_text}</span></li>")
            }
            "accordion" => {
                let mot = self.motion_attrs(node);
                let is_open = matches!(self.prop(node, "open"), Some(Expr::Bool(true)));
                let open_attr = if is_open { " open" } else { "" };
                let aria_exp = if is_open { "true" } else { "false" };
                let title = html_escape(node.label.as_deref().unwrap_or("Question"));
                let prop_body = match self.prop(node, "text") {
                    Some(Expr::Str(s)) => format!("<p class=\"sc-acc-p\">{}</p>", html_escape(s)),
                    _ => String::new(),
                };
                let children_body = self.render_children(node);
                let mut adecls = vec![
                    "width:100%".to_string(),
                    "border-radius:14px".to_string(),
                    format!("border:1px solid {}", if self.is_light() { "#E2E8F0" } else { "rgba(255,255,255,0.12)" }),
                    format!("background:{}", if self.is_light() { "#FFFFFF" } else { "rgba(15,22,36,0.72)" }),
                    "overflow:hidden".to_string(),
                ];
                adecls.extend(decls);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", adecls.join(";")));
                format!("<details class=\"{cls} sc-acc\"{open_attr}{data_id_attr}{mot}><summary aria-expanded=\"{aria_exp}\">{title}</summary><div class=\"sc-acc-body\">{prop_body}{children_body}</div></details>")
            }
            "icon" => {
                let name = html_escape(node.label.as_deref().unwrap_or("sparkles"));
                let size = self.prop(node, "size").and_then(expr_num).unwrap_or(20.0).round() as i32;
                let color = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#2563EB"));
                if self.has_use("bootstrap-icons") {
                    format!("<i class=\"bi bi-{name}\"{data_id_attr} style=\"font-size:{size}px;color:{color};line-height:1\" aria-hidden=\"true\"></i>")
                } else {
                    format!("<i data-lucide=\"{name}\"{data_id_attr} style=\"width:{size}px;height:{size}px;color:{color};display:inline-flex\" aria-hidden=\"true\"></i>")
                }
            }
            "modal" => {
                let mot = self.motion_attrs(node);
                let (title_html, title_bind) = self.render_text(node.label.as_deref().unwrap_or("Dialog"));
                let title_attr = html_escape(node.label.as_deref().unwrap_or("Dialog"));
                let mut h3_id_attr = String::new();
                if let Some((_bid, expr)) = title_bind {
                    let tid = self.fresh_id("el");
                    h3_id_attr = format!(" data-sc-id=\"{tid}\"");
                    self.bindings.push(Binding { id: tid, attr: "text", expr });
                }
                let mid = self.ensure_id(&mut data_id_attr);
                let close_js = if !node.on_close.is_empty() {
                    self.stmts_to_js(&node.on_close)
                } else {
                    match self.prop(node, "show") {
                        Some(Expr::Ident(st)) => format!("S.{st} = false;"),
                        _ => String::new(),
                    }
                };
                if !close_js.is_empty() {
                    self.close_handlers.push((mid.clone(), close_js));
                }
                let body = self.render_children(node);
                let (mbg, mbd, mfg) = if self.is_light() {
                    ("#FFFFFF", "#E2E8F0", "#0F172A")
                } else {
                    ("#0F1626", "rgba(255,255,255,0.14)", "#F5F8FF")
                };
                self.css_rules.push(format!(
                    ".{cls}{{position:fixed;inset:0;z-index:940;display:grid;place-items:center;padding:20px;background:rgba(15,23,42,.56);backdrop-filter:blur(8px);-webkit-backdrop-filter:blur(8px)}}.{cls} .sc-modal-box{{width:min(540px,94vw);max-height:88vh;overflow:auto;border-radius:18px;background:{mbg};color:{mfg};border:1px solid {mbd};padding:24px;display:flex;flex-direction:column;gap:16px;box-shadow:0 24px 64px rgba(0,0,0,.35)}}.{cls} .sc-modal-hd{{display:flex;align-items:center;justify-content:space-between;gap:12px}}.{cls} .sc-modal-hd h3{{margin:0;font-size:20px;font-weight:800}}.{cls} .sc-modal-x{{border:1px solid {mbd};background:transparent;color:{mfg};width:32px;height:32px;border-radius:9px;font-size:20px;line-height:1;display:grid;place-items:center;cursor:pointer}}"
                ));
                format!("<div class=\"{cls} sc-modal-ov\" role=\"dialog\" aria-modal=\"true\" data-sc-dialog=\"modal\" data-sc-label=\"{title_attr}\"{data_id_attr}{mot}><div class=\"sc-modal-box\"><div class=\"sc-modal-hd\"><h3{h3_id_attr}>{title_html}</h3><button type=\"button\" class=\"sc-modal-x\" data-sc-modal-close=\"{mid}\" aria-label=\"Close\">×</button></div>{body}</div></div>")
            }
            "drawer" => {
                let mot = self.motion_attrs(node);
                let (title_html, title_bind) = self.render_text(node.label.as_deref().unwrap_or("Panel"));
                let title_attr = html_escape(node.label.as_deref().unwrap_or("Panel"));
                let mut h3_id_attr = String::new();
                if let Some((_bid, expr)) = title_bind {
                    let tid = self.fresh_id("el");
                    h3_id_attr = format!(" data-sc-id=\"{tid}\"");
                    self.bindings.push(Binding { id: tid, attr: "text", expr });
                }
                let side = match self.prop(node, "side") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "left" => "left",
                    _ => "right",
                };
                let width = self.prop(node, "width").and_then(expr_num).unwrap_or(390.0).clamp(260.0, 680.0).round() as i32;
                let mid = self.ensure_id(&mut data_id_attr);
                let close_js = if !node.on_close.is_empty() {
                    self.stmts_to_js(&node.on_close)
                } else {
                    match self.prop(node, "show") {
                        Some(Expr::Ident(st)) => format!("S.{st} = false;"),
                        _ => String::new(),
                    }
                };
                if !close_js.is_empty() {
                    self.close_handlers.push((mid.clone(), close_js));
                }
                let body = self.render_children(node);
                let (mbg, mbd, mfg) = if self.is_light() {
                    ("#FFFFFF", "#E2E8F0", "#0F172A")
                } else {
                    ("#0F1626", "rgba(255,255,255,0.14)", "#F5F8FF")
                };
                let justify = if side == "left" { "flex-start" } else { "flex-end" };
                let border_side = if side == "left" { format!("border-right:1px solid {mbd}") } else { format!("border-left:1px solid {mbd}") };
                self.css_rules.push(format!(
                    ".{cls}{{position:fixed;inset:0;z-index:945;display:flex;justify-content:{justify};background:rgba(15,23,42,.5);backdrop-filter:blur(6px);-webkit-backdrop-filter:blur(6px)}}.{cls} .sc-drawer-box{{width:min({width}px,92vw);height:100%;overflow:auto;background:{mbg};color:{mfg};{border_side};padding:24px;display:flex;flex-direction:column;gap:16px;box-shadow:0 24px 64px rgba(0,0,0,.32)}}.{cls} .sc-modal-hd{{display:flex;align-items:center;justify-content:space-between;gap:12px}}.{cls} .sc-modal-hd h3{{margin:0;font-size:20px;font-weight:800}}.{cls} .sc-modal-x{{border:1px solid {mbd};background:transparent;color:{mfg};width:32px;height:32px;border-radius:9px;font-size:20px;line-height:1;display:grid;place-items:center;cursor:pointer}}"
                ));
                format!("<div class=\"{cls} sc-drawer-ov\" role=\"dialog\" aria-modal=\"true\" data-sc-dialog=\"drawer\" data-sc-label=\"{title_attr}\"{data_id_attr}{mot}><aside class=\"sc-drawer-box\"><div class=\"sc-modal-hd\"><h3{h3_id_attr}>{title_html}</h3><button type=\"button\" class=\"sc-modal-x\" data-sc-modal-close=\"{mid}\" aria-label=\"Close\">×</button></div>{body}</aside></div>")
            }
            "tabs" => {
                let mot = self.motion_attrs(node);
                let mut btns = String::new();
                let mut panels = String::new();
                let gap = self.prop(node, "gap").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "6px".into());
                let variant = match self.prop(node, "variant") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.as_str(),
                    _ => "pills",
                };
                let mut active_idx = 0usize;
                for (i, ch) in node.children.iter().enumerate() {
                    if ch.kind == "tab" && matches!(self.prop(ch, "active"), Some(Expr::Bool(true))) {
                        active_idx = i;
                        break;
                    }
                }
                for (i, ch) in node.children.iter().enumerate() {
                    if ch.kind != "tab" { continue; }
                    let label = html_escape(ch.label.as_deref().unwrap_or("Tab"));
                    let is_act = i == active_idx;
                    let sel = if is_act { "true" } else { "false" };
                    let hid = if is_act { "" } else { " hidden" };
                    let pbody = self.render_children(ch);
                    let mut btn_id_attr = String::new();
                    if !ch.on_click.is_empty() {
                        let bid = self.fresh_id("tab");
                        let body = self.stmts_to_js(&ch.on_click);
                        self.handlers.push((bid.clone(), body));
                        btn_id_attr = format!(" data-sc-id=\"{bid}\" data-sc-click-id=\"{bid}\"");
                    }
                    let swatch_html = match self.prop(ch, "swatch") {
                        Some(Expr::Color(c)) | Some(Expr::Str(c)) | Some(Expr::Ident(c)) => {
                            format!("<span class=\"sc-tab-dot\" style=\"background:{}\" aria-hidden=\"true\"></span>", html_escape(c))
                        }
                        _ => String::new(),
                    };
                    btns.push_str(&format!("<button type=\"button\" role=\"tab\" class=\"sc-tab-btn\" data-sc-tab-idx=\"{i}\" aria-selected=\"{sel}\"{btn_id_attr}>{swatch_html}{label}</button>"));
                    panels.push_str(&format!("<div role=\"tabpanel\" class=\"sc-tab-panel\" data-sc-panel-idx=\"{i}\"{hid}>{pbody}</div>"));
                }
                let def_accent = if self.is_light() { "#2563EB" } else { "#38BDF8" };
                let (tbd, tbg, tfg, tact, tabg) = if self.is_light() {
                    ("#E2E8F0", "#F1F5F9", "#475569", self.theme_get("accent", def_accent), "#FFFFFF")
                } else {
                    ("rgba(255,255,255,.12)", "rgba(255,255,255,.06)", "#CBD5E1", self.theme_get("accent", def_accent), "rgba(255,255,255,.14)")
                };
                let bar_css = match variant {
                    "underline" => format!(
                        ".{cls} .sc-tab-bar{{display:flex;flex-wrap:wrap;gap:calc({gap} + 10px);padding:0;background:transparent;border:0;border-bottom:1px solid {tbd};width:100%}}.{cls} .sc-tab-btn{{border:0;border-bottom:2px solid transparent;margin-bottom:-1px;background:transparent;color:{tfg};font:600 14.5px/1.2 inherit;padding:10px 4px;border-radius:0;cursor:pointer;display:inline-flex;align-items:center;gap:8px;transition:color .16s,border-color .16s}}.{cls} .sc-tab-btn[aria-selected=true]{{background:transparent;color:{tact};border-bottom-color:{tact};box-shadow:none}}"
                    ),
                    "swatches" => format!(
                        ".{cls} .sc-tab-bar{{display:flex;flex-wrap:wrap;gap:8px;padding:0;background:transparent;border:0;width:fit-content}}.{cls} .sc-tab-btn{{border:1px solid {tbd};background:{tbg};color:{tfg};font:600 14px/1.2 inherit;padding:9px 14px;border-radius:999px;cursor:pointer;display:inline-flex;align-items:center;gap:8px;transition:background .16s,color .16s,border-color .16s,box-shadow .16s}}.{cls} .sc-tab-btn[aria-selected=true]{{background:{tabg};color:{tact};border-color:{tact};box-shadow:0 2px 10px color-mix(in srgb,{tact} 20%,transparent)}}"
                    ),
                    _ => format!(
                        ".{cls} .sc-tab-bar{{display:flex;flex-wrap:wrap;gap:{gap};padding:5px;border-radius:12px;background:{tbg};border:1px solid {tbd};width:fit-content;max-width:100%}}.{cls} .sc-tab-btn{{border:0;background:transparent;color:{tfg};font:600 14px/1.2 inherit;padding:9px 16px;border-radius:9px;cursor:pointer;display:inline-flex;align-items:center;gap:8px;transition:background .16s,color .16s}}.{cls} .sc-tab-btn[aria-selected=true]{{background:{tabg};color:{tact};box-shadow:0 1px 4px rgba(0,0,0,.12)}}"
                    ),
                };
                self.css_rules.push(format!(
                    ".{cls}{{width:100%;display:flex;flex-direction:column;gap:16px}}{bar_css}.{cls} .sc-tab-dot{{width:12px;height:12px;border-radius:999px;flex:0 0 12px;box-shadow:inset 0 0 0 1px rgba(0,0,0,.16)}}.{cls} .sc-tab-panel{{display:flex;flex-direction:column;gap:14px}}[data-sc-hdr-theme=light] .{cls} .sc-tab-btn{{color:#475569}}[data-sc-hdr-theme=light] .{cls} .sc-tab-btn[aria-selected=true]{{color:{tact}}}"
                ));
                format!("<div class=\"{cls} sc-tabs\" data-sc-tabs=\"1\" data-sc-tab-variant=\"{variant}\"{data_id_attr}{mot}><div class=\"sc-tab-bar\" role=\"tablist\">{btns}</div><div class=\"sc-tab-panels\">{panels}</div></div>")
            }
            "chapter" => {
                let mut cdecls = vec![
                    "font:700 12px/1 ui-monospace,SFMono-Regular,Consolas,monospace".to_string(),
                    "letter-spacing:.12em".to_string(),
                    "opacity:.86".to_string(),
                    "white-space:nowrap".to_string(),
                ];
                cdecls.extend(decls);
                self.css_rules.push(format!(".{cls}{{{}}}", cdecls.join(";")));
                format!("<span class=\"{cls} sc-chapter\" data-sc-chapter=\"1\">01 / 01</span>")
            }
            "scroll_cue" => {
                let lbl = html_escape(node.label.as_deref().unwrap_or("Scroll"));
                let mut sdecls = vec![
                    "display:inline-flex".to_string(),
                    "flex-direction:column".to_string(),
                    "align-items:center".to_string(),
                    "gap:8px".to_string(),
                    "font:600 11px/1 inherit".to_string(),
                    "letter-spacing:.18em".to_string(),
                    "text-transform:uppercase".to_string(),
                    "opacity:.82".to_string(),
                ];
                sdecls.extend(decls);
                self.css_rules.push(format!(".{cls}{{{}}}", sdecls.join(";")));
                format!("<div class=\"{cls} sc-scroll-cue\" aria-hidden=\"true\"><span>{lbl}</span><i class=\"sc-cue-line\"></i></div>")
            }
            "theme_toggle" => {
                let lbl = html_escape(node.label.as_deref().unwrap_or("Toggle color theme"));
                let (bg_c, bd_c, fg_c) = if self.is_light() {
                    ("#F1F5F9", "#CBD5E1", "#0F172A")
                } else {
                    ("rgba(255,255,255,.08)", "rgba(255,255,255,.16)", "#F5F8FF")
                };
                self.css_rules.push(format!(
                    ".{cls}{{display:inline-flex;align-items:center;justify-content:center;gap:6px;padding:7px 11px;border-radius:10px;border:1px solid {bd_c};background:{bg_c};color:{fg_c};font:600 13px/1 inherit;cursor:pointer;transition:background .16s,border-color .16s}}.{cls}:hover{{opacity:.88}}"
                ));
                format!(
                    "<button type=\"button\" class=\"{cls} sc-theme-toggle\" data-sc-theme-toggle=\"1\" aria-label=\"{lbl}\" title=\"{lbl}\"><span class=\"sc-tt-ico\" aria-hidden=\"true\"></span><span class=\"sc-tt-lbl\">{lbl}</span></button>"
                )
            }
            "prose" | "markdown" => {
                let md = node.label.as_deref().unwrap_or("");
                let html = render_markdown_safe(md);
                let (fg, muted, bd, code_bg, accent) = if self.is_light() {
                    (self.theme_get("fg", "#0F172A"), self.theme_get("muted", "#475569"), "#E2E8F0", "#F1F5F9", self.theme_get("accent", "#2563EB"))
                } else {
                    (self.theme_get("fg", "#F5F8FF"), self.theme_get("muted", "#94A3B8"), "rgba(255,255,255,.14)", "rgba(255,255,255,.08)", self.theme_get("accent", "#38BDF8"))
                };
                self.css_rules.push(format!(
                    ".{cls}{{line-height:1.7;color:{fg};max-width:72ch;width:100%}}.{cls} h1,.{cls} h2,.{cls} h3,.{cls} h4{{margin:1.2em 0 .45em;line-height:1.2;letter-spacing:-0.02em;font-weight:800}}.{cls} h1:first-child,.{cls} h2:first-child,.{cls} h3:first-child{{margin-top:0}}.{cls} p{{margin:0 0 1em;overflow-wrap:anywhere}}.{cls} ul{{margin:0 0 1em;padding-left:1.35em}}.{cls} li{{margin:.32em 0}}.{cls} code{{background:{code_bg};padding:2px 6px;border-radius:6px;font:600 .9em/1.3 ui-monospace,SFMono-Regular,Consolas,monospace}}.{cls} pre{{background:#0F172A;color:#E2E8F0;padding:16px 18px;border-radius:12px;overflow-x:auto;margin:0 0 1.2em;font:500 13.5px/1.55 ui-monospace,SFMono-Regular,Consolas,monospace}}.{cls} pre code{{background:transparent;padding:0;color:inherit;font-weight:500}}.{cls} blockquote{{margin:0 0 1em;padding:10px 16px;border-left:3px solid {accent};color:{muted};background:{code_bg};border-radius:0 8px 8px 0}}.{cls} a{{color:{accent};font-weight:600;text-decoration:underline;text-underline-offset:3px}}.{cls} hr{{border:0;border-top:1px solid {bd};margin:1.4em 0}}"
                ));
                let mut pdecls = decls;
                if !pdecls.is_empty() {
                    self.css_rules.push(format!(".{cls}{{{}}}", pdecls.join(";")));
                }
                pdecls.clear();
                format!("<article class=\"{cls} sc-prose\"{data_id_attr}>{html}</article>")
            }
            "if" => {
                let body = self.render_children(node);
                format!("<div class=\"sc-if\"{data_id_attr}>{body}</div>")
            }
            "tab" => {
                self.render_children(node)
            }
            "toast" => {
                let variant = match self.prop(node, "variant") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.as_str(),
                    _ => "success",
                };
                let (tbg, tbd, tfg) = match variant {
                    "danger" => ("#991B1B", "#DC2626", "#FFFFFF"),
                    "warning" => ("#92400E", "#D97706", "#FFFFFF"),
                    "info" => ("#1E40AF", "#2563EB", "#FFFFFF"),
                    _ => ("#065F46", "#10B981", "#FFFFFF"),
                };
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or("Saved"));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                self.css_rules.push(format!(
                    ".{cls}{{position:fixed;bottom:24px;right:24px;z-index:960;padding:13px 18px;border-radius:12px;background:{tbg};border:1px solid {tbd};color:{tfg};font:600 14.5px/1.35 inherit;box-shadow:0 16px 40px rgba(0,0,0,.28);max-width:min(380px,calc(100vw - 48px))}}"
                ));
                format!("<div role=\"status\" class=\"{cls} sc-toast\"{data_id_attr}>{html_text}</div>")
            }
            "for" | "each" => {
                let alias = node.label.clone().unwrap_or_else(|| "item".into());
                let list_name = match self.prop(node, "in") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.clone(),
                    _ => "items".into(),
                };
                if !self.for_sources.contains(&list_name) {
                    self.for_sources.push(list_name.clone());
                }
                let search_attr = match self.prop(node, "search") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => format!(" data-sc-search=\"{}\"", html_escape(s)),
                    _ => String::new(),
                };
                let sort_attr = match self.prop(node, "sort") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => format!(" data-sc-sort=\"{}\"", html_escape(s)),
                    _ => String::new(),
                };
                let empty_attr = match self.prop(node, "empty") {
                    Some(Expr::Str(s)) => format!(" data-sc-empty=\"{}\"", html_escape(s)),
                    _ => String::new(),
                };
                let cols = self.prop(node, "cols").map(|e| self.css_val(e, "")).unwrap_or_else(|| "3".into());
                let gap = self.prop(node, "gap").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "16px".into());
                let prev_alias = self.for_alias.replace(alias.clone());
                let tpl_html = self.render_children(node);
                self.for_alias = prev_alias;
                self.css_rules.push(format!(
                    ".{cls}{{display:grid;width:100%;gap:{gap};grid-template-columns:repeat(auto-fit,minmax(min(100%,240px),1fr))}}@media(min-width:960px){{.{cls}{{grid-template-columns:repeat({cols},minmax(0,1fr))}}}}"
                ));
                format!(
                    "<div class=\"{cls}\" data-sc-for=\"{}\" data-sc-as=\"{}\"{search_attr}{sort_attr}{empty_attr}{data_id_attr}><template>{tpl_html}</template></div>",
                    html_escape(&list_name), html_escape(&alias)
                )
            }
            "alert" => {
                let variant = match self.prop(node, "variant") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.as_str(),
                    _ => "info",
                };
                let (abg, aborder, afg) = if self.is_light() {
                    match variant {
                        "success" => ("#ECFDF5", "#A7F3D0", "#065F46"),
                        "warning" => ("#FFFBEB", "#FDE68A", "#92400E"),
                        "danger" => ("#FEF2F2", "#FECACA", "#991B1B"),
                        _ => ("#EFF6FF", "#BFDBFE", "#1E40AF"),
                    }
                } else {
                    match variant {
                        "success" => ("rgba(16,185,129,.14)", "rgba(16,185,129,.38)", "#6EE7B7"),
                        "warning" => ("rgba(245,158,11,.14)", "rgba(245,158,11,.38)", "#FCD34D"),
                        "danger" => ("rgba(244,63,94,.14)", "rgba(244,63,94,.38)", "#FDA4AF"),
                        _ => ("rgba(56,189,248,.14)", "rgba(56,189,248,.38)", "#7DD3FC"),
                    }
                };
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or(""));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                let mut rdecls = vec![
                    format!("padding:13px 16px;border-radius:12px;border:1px solid {aborder};background:{abg};color:{afg};font-size:14.5px;line-height:1.5;font-weight:500"),
                ];
                rdecls.extend(decls);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", rdecls.join(";")));
                format!("<div role=\"alert\" class=\"{cls} sc-alert\"{data_id_attr}>{html_text}</div>")
            }
            "chart" => {
                let ctype = match self.prop(node, "type") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.clone(),
                    _ => "bar".into(),
                };
                let clabel = match self.prop(node, "label") {
                    Some(Expr::Str(s)) => s.clone(),
                    _ => node.label.clone().unwrap_or_else(|| "Series".into()),
                };
                let color = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", "#2563EB"));
                let height = self.prop(node, "height").and_then(expr_num).unwrap_or(260.0).round() as i32;
                let labels_json = match self.prop(node, "labels") {
                    Some(Expr::Tuple(items)) | Some(Expr::List(items)) => items
                        .iter()
                        .map(|e| match e {
                            Expr::Str(s) => format!("\"{}\"", json_escape(s)),
                            other => format!("\"{}\"", json_escape(&self.css_val(other, ""))),
                        })
                        .collect::<Vec<_>>()
                        .join(","),
                    _ => "\"Q1\",\"Q2\",\"Q3\",\"Q4\"".into(),
                };
                let data_json = match self.prop(node, "data") {
                    Some(Expr::Tuple(items)) | Some(Expr::List(items)) => items
                        .iter()
                        .map(|e| fmt_num(expr_num(e).unwrap_or(0.0)))
                        .collect::<Vec<_>>()
                        .join(","),
                    _ => "12,19,27,34".into(),
                };
                let cfg = format!(
                    "{{\"type\":\"{}\",\"label\":\"{}\",\"color\":\"{}\",\"labels\":[{labels_json}],\"data\":[{data_json}],\"light\":{}}}",
                    json_escape(&ctype), json_escape(&clabel), json_escape(&color), self.is_light()
                );
                self.css_rules.push(format!(".{cls}{{position:relative;width:100%;height:{height}px}}"));
                format!(
                    "<div class=\"{cls} sc-chart\"{data_id_attr}><canvas data-sc-chart=\"{}\"></canvas></div>",
                    html_escape(&cfg)
                )
            }
            "mini3d" => {
                self.mini3d_count += 1;
                let mot = self.motion_attrs(node);
                let mesh = match self.prop(node, "mesh") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.clone(),
                    _ => node.label.clone().unwrap_or_else(|| "orb".into()),
                };
                let material = match self.prop(node, "material") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.clone(),
                    _ => "glass".into(),
                };
                let follow = match self.prop(node, "follow") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.clone(),
                    _ => "pointer".into(),
                };
                let no_frame = matches!(self.prop(node, "frame"), Some(Expr::Bool(false)));
                let color = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" }));
                let ratio = match self.prop(node, "ratio") {
                    Some(Expr::Str(s)) => s.clone(),
                    Some(e) => self.css_val(e, ""),
                    None => "16/10".into(),
                };
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "14px".into());
                let explicit_bg = self.prop(node, "bg").map(|e| self.css_val(e, ""));
                let (m_border, m_bg) = if no_frame {
                    ("border:0".to_string(), "background:transparent".to_string())
                } else if let Some(b) = explicit_bg {
                    (format!("border:1px solid {}", if self.is_light() { "rgba(15,23,42,.10)" } else { "rgba(255,255,255,.12)" }), format!("background:{b}"))
                } else if self.is_light() {
                    ("border:1px solid rgba(15,23,42,.10)".to_string(), format!("background:radial-gradient(circle at 50% 40%,color-mix(in srgb,{color} 18%,transparent),rgba(241,245,249,.75) 75%)"))
                } else {
                    ("border:1px solid rgba(255,255,255,.12)".to_string(), format!("background:radial-gradient(circle at 50% 40%,color-mix(in srgb,{color} 22%,transparent),rgba(6,10,18,.88) 72%)"))
                };
                self.css_rules.push(format!(
                    ".{cls}{{position:relative;width:100%;aspect-ratio:{ratio};border-radius:{radius};overflow:hidden;{m_border};{m_bg}}}"
                ));
                format!(
                    "<figure class=\"{cls} sc-mini3d\" style=\"margin:0\" data-sc-mini3d=\"1\" data-sc-mesh=\"{}\" data-sc-color=\"{}\" data-sc-mat=\"{}\" data-sc-follow=\"{}\"{data_id_attr}{mot} aria-label=\"{} 3D preview\"></figure>",
                    html_escape(&mesh), html_escape(&color), html_escape(&material), html_escape(&follow), html_escape(&mesh)
                )
            }
            "shader" => {
                let sh_id = self.fresh_id("shader");
                let mot = self.motion_attrs(node);
                let frag = match self.prop(node, "frag") {
                    Some(Expr::Str(s)) => s.clone(),
                    _ => "frag = vec4(uColor * (0.5 + 0.5 * sin(vUv.x * 6.28 + uTime)), 1.0);".into(),
                };
                let speed = self.prop(node, "speed").and_then(expr_num).unwrap_or(1.0);
                let alpha = match self.prop(node, "alpha") {
                    Some(Expr::Bool(b)) => *b,
                    _ => true,
                };
                let color_expr = self.prop(node, "color").map(|e| self.expr_to_js(e, false)).unwrap_or_else(|| format!("\"{}\"", self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" })));
                let height = self.prop(node, "height").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "280px".into());
                let bg = self.prop(node, "bg").map(|e| self.css_val(e, "")).unwrap_or_else(|| "transparent".into());
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "0px".into());
                self.css_rules.push(format!(
                    ".{cls}{{position:relative;width:100%;height:{height};border-radius:{radius};overflow:hidden;background:{bg}}}.{cls}>canvas{{position:absolute;inset:0;width:100%;height:100%;display:block}}"
                ));
                self.shaders.push(ShaderSpec { id: sh_id.clone(), frag, speed, alpha, color_expr });
                format!("<div class=\"{cls} sc-shader\" data-sc-shader=\"{sh_id}\"{data_id_attr}{mot}><canvas aria-hidden=\"true\"></canvas></div>")
            }
            "video" => {
                let mot = self.motion_attrs(node);
                let raw_src = match self.prop(node, "src") {
                    Some(Expr::Str(s)) => s.clone(),
                    _ => "".into(),
                };
                let src = html_escape(&self.resolve_asset(&raw_src));
                let poster_attr = match self.prop(node, "poster") {
                    Some(Expr::Str(s)) => format!(" poster=\"{}\"", html_escape(&self.resolve_asset(s))),
                    _ => String::new(),
                };
                let ratio = self.prop(node, "ratio").map(|e| self.css_val(e, "")).unwrap_or_else(|| "16/9".into());
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "18px".into());
                let fit = match self.prop(node, "fit") {
                    Some(Expr::Ident(s)) if s == "contain" => "contain",
                    _ => "cover",
                };
                let mut flags = String::from(" playsinline");
                if matches!(self.prop(node, "autoplay"), Some(Expr::Bool(true))) { flags.push_str(" autoplay"); }
                if matches!(self.prop(node, "loop"), Some(Expr::Bool(true))) { flags.push_str(" loop"); }
                if matches!(self.prop(node, "muted"), Some(Expr::Bool(true))) { flags.push_str(" muted"); }
                if !matches!(self.prop(node, "controls"), Some(Expr::Bool(false))) { flags.push_str(" controls"); }
                self.css_rules.push(format!(
                    ".{cls}{{position:relative;width:100%;aspect-ratio:{ratio};border-radius:{radius};overflow:hidden;margin:0;border:1px solid rgba(255,255,255,.12);background:#05070d}}.{cls} video{{width:100%;height:100%;object-fit:{fit};display:block}}"
                ));
                format!("<figure class=\"{cls}\"{data_id_attr}{mot}><video src=\"{src}\"{poster_attr}{flags}></video></figure>")
            }
            "form" => {
                let mot = self.motion_attrs(node);
                let action = match self.prop(node, "action") {
                    Some(Expr::Str(s)) if is_safe_url(s) => s.clone(),
                    _ => String::new(),
                };
                let method = match self.prop(node, "method") {
                    Some(Expr::Str(s)) | Some(Expr::Ident(s)) => s.to_uppercase(),
                    _ => "POST".into(),
                };
                let format = match self.prop(node, "format") {
                    Some(Expr::Str(s)) | Some(Expr::Ident(s)) if s.eq_ignore_ascii_case("json") => "json".into(),
                    _ => "form".into(),
                };
                let headers_json = match self.prop(node, "headers") {
                    Some(Expr::Object(ps)) => props_to_json_obj(ps),
                    _ => "{}".into(),
                };
                let reset = matches!(self.prop(node, "reset"), Some(Expr::Bool(true)));
                let state_prefix = match self.prop(node, "state") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => Some(s.clone()),
                    _ => None,
                };
                let track_name = match self.prop(node, "track") {
                    Some(Expr::Str(s)) | Some(Expr::Ident(s)) => Some(s.clone()),
                    _ => None,
                };
                let action_attr = if !action.is_empty() {
                    format!(" action=\"{}\"", html_escape(&action))
                } else {
                    String::new()
                };
                if !node.on_submit.is_empty() || !node.on_success.is_empty() || !node.on_error.is_empty() || !action.is_empty() || state_prefix.is_some() {
                    let id = self.ensure_id(&mut data_id_attr);
                    let body_js = self.stmts_to_js(&node.on_submit);
                    let success_js = self.stmts_to_js(&node.on_success);
                    let error_js = self.stmts_to_js(&node.on_error);
                    self.submit_handlers.push(FormSpec {
                        id,
                        action,
                        method,
                        format,
                        headers_json,
                        reset,
                        state_prefix,
                        track_name,
                        body_js,
                        success_js,
                        error_js,
                    });
                }
                let mut fdecls = vec!["display:flex".to_string(), "flex-direction:column".to_string(), "width:100%".to_string()];
                fdecls.extend(decls);
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", fdecls.join(";")));
                format!("<form class=\"{cls}\"{action_attr}{data_id_attr}{mot} data-sc-form=\"1\">{body}</form>")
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
                format!("<div class=\"{cls} sc-overlay\"{data_id_attr}>{body}</div>")
            }
            "row" => {
                let mut rdecls = vec!["display:flex".to_string(), "flex-direction:row".to_string(), "pointer-events:auto".to_string()];
                if let Some(Expr::Bool(true)) = self.prop(node, "wrap") {
                    rdecls.push("flex-wrap:wrap".into());
                    if self.prop(node, "justify").is_none() {
                        rdecls.push("justify-content:center".into());
                    }
                }
                rdecls.extend(decls);
                if let Some(Expr::Ident(v)) = self.prop(node, "collapse")
                    && v == "mobile" {
                        extra_css.push_str(&format!(
                            "@media(max-width:860px){{.{cls}{{flex-direction:column;align-items:stretch;gap:36px}}}}"
                        ));
                    }
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", rdecls.join(";")));
                format!("<div class=\"{cls}\"{data_id_attr}>{body}</div>")
            }
            "stack" => {
                let mot = self.motion_attrs(node);
                let mut sdecls = vec!["display:flex".to_string(), "flex-direction:column".to_string()];
                sdecls.extend(decls);
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", sdecls.join(";")));
                format!("<div class=\"{cls}\"{data_id_attr}{mot}>{body}</div>")
            }
            "grid" => {
                let cols = self.prop(node, "cols").map(|e| self.css_val(e, "")).unwrap_or_else(|| "3".into());
                let min_item = self.prop(node, "minItem").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "220px".into());
                let mot = self.motion_attrs(node);
                let mut gdecls = vec![
                    "display:grid".to_string(),
                    format!("grid-template-columns:repeat(auto-fit,minmax(min(100%,{min_item}),1fr))"),
                ];
                gdecls.extend(decls);
                extra_css.push_str(&format!(
                    "@media(min-width:960px){{.{cls}{{grid-template-columns:repeat({cols},minmax(0,1fr))}}}}"
                ));
                let body = self.render_children(node);
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", gdecls.join(";")));
                format!("<div class=\"{cls}\"{data_id_attr}{mot}>{body}</div>")
            }
            "card" => {
                let is3d = self.is_3d(node);
                let mot = self.motion_attrs(node);
                let base_shadow = if self.is_light() { "0 2px 12px rgba(15,23,42,0.06)" } else { "0 16px 48px rgba(0,0,0,0.28)" };
                decls.push(format!("display:flex;flex-direction:column;position:relative;box-shadow:{base_shadow}"));
                let body = self.render_children(node);
                let mut attrs = format!("{data_id_attr}{mot}");
                let mut exp_btn = String::new();
                if is3d {
                    let depth = self.depth_px(node, 14);
                    let tilt = self.tilt_deg(node, 11.0);
                    let (w1, w2, card_bd, card_sh) = if self.is_light() {
                        ("#E2E8F0", "#CBD5E1", "rgba(15,23,42,0.08)", "0 12px 32px rgba(15,23,42,0.10)")
                    } else {
                        ("#0F172A", "#334155", "rgba(255,255,255,0.08)", "0 16px 48px rgba(0,0,0,0.28)")
                    };
                    let wall = make_slab_extrusion(depth, w1, w2);
                    let hover_scale = match self.prop(node, "hover") {
                        Some(Expr::Object(props)) => prop_num(props, "scale").unwrap_or(1.075),
                        _ => 1.075,
                    };
                    let dz = (hover_scale - 1.0).max(0.02);
                    let def_accent = if self.is_light() { "#2563EB" } else { "#38BDF8" };
                    let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", def_accent));
                    decls.push(format!(
                        "transform-style:preserve-3d;transform:perspective(1150px) rotateX(calc(var(--lrx,0deg) * var(--sc-depth,1))) rotateY(calc(var(--lry,0deg) * var(--sc-depth,1))) translateZ(calc(var(--lz,0px) * var(--sc-depth,1))) scale(calc(1 + var(--lsc,0) * {dz:.3} * var(--sc-depth,1)));box-shadow:{card_sh},0 0 0 1px {card_bd};transition:transform .32s cubic-bezier(.2,1.25,.32,1),box-shadow .32s ease,border-color .28s ease;will-change:transform"
                    ));
                    let expandable = !matches!(self.prop(node, "expandable"), Some(Expr::Bool(false)));
                    if expandable {
                        attrs.push_str(&format!(" data-sc-3d=\"card\" data-sc-tilt=\"{tilt}\" data-sc-expandable=\"1\""));
                        let (exp_title, exp_aria) = if self.lang == "ru" {
                            ("Открыть почти на весь экран", "Раскрыть карточку")
                        } else {
                            ("Expand card", "Expand card")
                        };
                        exp_btn = format!("<button type=\"button\" class=\"sc-exp-btn\" data-sc-expand=\"1\" title=\"{exp_title}\" aria-label=\"{exp_aria}\">⤢</button>");
                    } else {
                        attrs.push_str(&format!(" data-sc-3d=\"card\" data-sc-tilt=\"{tilt}\""));
                    }
                    extra_css.push_str(&format!(
                        ".{cls}:hover{{--lz:48px;--lsc:1;z-index:12;border-color:{accent};box-shadow:{wall},0 24px 60px rgba(15,23,42,.24),0 0 36px color-mix(in srgb,{accent} 24%,transparent)}}\
.{cls}:hover .sc-exp-btn{{opacity:1;transform:translateZ(calc(38px * var(--sc-depth,1))) scale(1)}}\
.{cls}>*{{transition:transform .34s cubic-bezier(.2,1.25,.32,1)}}\
.{cls}:hover>figure{{transform:translateZ(calc(40px * var(--sc-depth,1))) scale(1.04)}}\
.{cls}:hover>h1,.{cls}:hover>h2,.{cls}:hover>h3,.{cls}:hover>h4{{transform:translateZ(calc(32px * var(--sc-depth,1)))}}\
.{cls}:hover>span{{transform:translateZ(calc(24px * var(--sc-depth,1)))}}\
.{cls}:hover>p,.{cls}:hover>ul{{transform:translateZ(calc(18px * var(--sc-depth,1)))}}\
.{cls}:hover>div,.{cls}:hover>a{{transform:translateZ(calc(30px * var(--sc-depth,1)))}}\
.{cls}::after{{content:'';position:absolute;inset:0;border-radius:inherit;pointer-events:none;opacity:var(--lgop,0);transition:opacity .28s ease;background:radial-gradient(circle at var(--lgx,50%) var(--lgy,25%),rgba(255,255,255,.28),transparent 58%);mix-blend-mode:screen}}"
                    ));
                }
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<article class=\"{cls}\"{attrs}>{exp_btn}{body}</article>")
            }
            "heading" => {
                let tag = match self.prop(node, "level").and_then(expr_num).map(|n| n.round() as i32) {
                    Some(1) => { self.heading_count += 1; "h1" }
                    Some(2) => "h2",
                    Some(3) => "h3",
                    Some(4) => "h4",
                    Some(5) => "h5",
                    Some(6) => "h6",
                    _ => {
                        self.heading_count += 1;
                        if self.heading_count == 1 { "h1" } else { "h2" }
                    }
                };
                let is3d = self.is_3d(node);
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or(""));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                data_id_attr.push_str(&self.motion_attrs(node));
                if is3d {
                    let depth = self.depth_px(node, 18);
                    let tilt = self.tilt_deg(node, 14.0);
                    let style_clean = matches!(self.prop(node, "style"), Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "clean" || s == "editorial");
                    let no_glow = matches!(self.prop(node, "glow"), Some(Expr::Ident(s)) if s == "none");
                    let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" }));
                    let ext = if style_clean {
                        if no_glow {
                            "0 8px 28px rgba(0,0,0,0.22)".to_string()
                        } else {
                            "0 12px 32px rgba(0,0,0,0.24),0 2px 0 rgba(255,255,255,0.12)".to_string()
                        }
                    } else if no_glow {
                        make_text_extrusion_noglow(depth)
                    } else {
                        make_text_extrusion(depth, &accent)
                    };
                    decls.push(format!("line-height:1.02;letter-spacing:-0.03em;margin:0;display:inline-block;position:relative;transform-style:preserve-3d;transform:perspective(950px) rotateX(calc(var(--rx,8deg) * var(--sc-depth,1))) rotateY(calc(var(--ry,-10deg) * var(--sc-depth,1))) translateZ(calc(20px * var(--sc-depth,1)));text-shadow:{ext};will-change:transform;cursor:default"));
                    data_id_attr.push_str(&format!(" data-sc-3d=\"text\" data-sc-tilt=\"{tilt}\""));
                } else {
                    decls.push(if self.is_light() {
                    "line-height:1.08;letter-spacing:-0.03em;margin:0".into()
                } else {
                    "line-height:1.08;letter-spacing:-0.03em;margin:0;text-shadow:0 4px 28px rgba(0,0,0,0.45)".into()
                });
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
                let input_type = match self.prop(node, "type") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => match s.as_str() {
                        "email" | "tel" | "url" | "password" | "number" | "search" | "range" => s.as_str(),
                        _ => "text",
                    },
                    _ => "text",
                };
                let range_attrs = if input_type == "range" {
                    let mn = self.prop(node, "min").and_then(expr_num).unwrap_or(0.0);
                    let mx = self.prop(node, "max").and_then(expr_num).unwrap_or(1.5);
                    let st = self.prop(node, "step").and_then(expr_num).unwrap_or(0.05);
                    let is_depth = matches!(self.prop(node, "bind"), Some(Expr::Ident(s)) if s == "depth" || s == "depth3d");
                    let d_attr = if is_depth { " data-sc-depth-slider=\"1\"" } else { "" };
                    format!(" min=\"{mn}\" max=\"{mx}\" step=\"{st}\"{d_attr}")
                } else {
                    String::new()
                };
                let req_attr = if matches!(self.prop(node, "required"), Some(Expr::Bool(true))) { " required" } else { "" };
                let name_attr = match self.prop(node, "name") {
                    Some(Expr::Str(s)) | Some(Expr::Ident(s)) => format!(" name=\"{}\"", html_escape(s)),
                    _ => match self.prop(node, "bind") {
                        Some(Expr::Ident(st)) => format!(" name=\"{st}\""),
                        _ => String::new(),
                    },
                };
                let label_html = node.label.as_deref().map(|l| format!("<span class=\"sc-in-label\">{}</span>", html_escape(l))).unwrap_or_default();
                let bind_attr = match self.prop(node, "bind") {
                    Some(Expr::Ident(st)) => format!(" data-sc-bind=\"{st}\""),
                    _ => String::new(),
                };
                let bg = self.prop(node, "bg").map(|e| self.css_bg_val(e)).unwrap_or_else(|| if self.is_light() { "#FFFFFF".into() } else { "rgba(15,22,36,0.92)".into() });
                let fg = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("fg", "#F4F7FC"));
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" }));
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "12px".into());
                let mot = self.motion_attrs(node);
                if input_type == "range" {
                    let rbg = if self.is_light() { "#F1F5F9" } else { "rgba(15,22,36,.82)" };
                    let rbd = if self.is_light() { "#CBD5E1" } else { "rgba(255,255,255,.14)" };
                    self.css_rules.push(format!(
                        ".{cls}{{display:inline-flex;align-items:center;gap:10px;padding:6px 12px;border-radius:999px;background:{rbg};border:1px solid {rbd}}}.{cls} .sc-in-label{{white-space:nowrap;font-size:10.5px}}.{cls} .sc-in-range{{accent-color:{accent};width:110px;cursor:pointer}}"
                    ));
                    format!("<label class=\"{cls}\"{data_id_attr}{mot}>{label_html}<input class=\"sc-in-range\" type=\"range\" placeholder=\"{placeholder}\"{range_attrs}{name_attr}{bind_attr}></label>")
                } else if is3d {
                    let (i_wall, i_bd) = if self.is_light() { ("#CBD5E1", "#CBD5E1") } else { ("#0F172A", "rgba(255,255,255,.16)") };
                    let wall = make_slab_extrusion(depth, i_wall, &accent);
                    self.css_rules.push(format!(
                        ".{cls}{{display:flex;flex-direction:column;gap:8px;width:100%;transform-style:preserve-3d;transform:perspective(950px) rotateX(calc(var(--rx,4deg) * var(--sc-depth,1))) rotateY(calc(var(--ry,-4deg) * var(--sc-depth,1)));transition:transform .28s cubic-bezier(.2,1.3,.3,1);will-change:transform}}.{cls}:focus-within{{transform:perspective(950px) rotateX(0deg) rotateY(0deg) translateZ(calc(18px * var(--sc-depth,1))) scale(1.015)}}.{cls} .sc-in-field{{width:100%;padding:15px 18px;border-radius:{radius};border:1px solid {i_bd};background:{bg};color:{fg};font:600 16px/1.2 inherit;outline:none;box-shadow:{wall};transition:border-color .22s ease,box-shadow .22s ease}}.{cls} .sc-in-field:focus{{border-color:{accent};box-shadow:0 0 0 3px color-mix(in srgb,{accent} 22%,transparent),{wall}}}"
                    ));
                    format!("<label class=\"{cls}\" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"{data_id_attr}{mot}>{label_html}<input class=\"sc-in-field\" type=\"{input_type}\" placeholder=\"{placeholder}\"{range_attrs}{name_attr}{req_attr}{bind_attr}></label>")
                } else {
                    let ibd = if self.is_light() { "#CBD5E1" } else { "rgba(255,255,255,.14)" };
                    self.css_rules.push(format!(
                        ".{cls}{{display:flex;flex-direction:column;gap:6px;width:100%}}.{cls} .sc-in-field{{width:100%;padding:11px 14px;border-radius:{radius};border:1px solid {ibd};background:{bg};color:{fg};font:500 15px/1.3 inherit;outline:none}}.{cls} .sc-in-field:focus{{border-color:{accent};box-shadow:0 0 0 3px color-mix(in srgb,{accent} 18%,transparent)}}"
                    ));
                    format!("<label class=\"{cls}\"{data_id_attr}{mot}>{label_html}<input class=\"sc-in-field\" type=\"{input_type}\" placeholder=\"{placeholder}\"{range_attrs}{name_attr}{req_attr}{bind_attr}></label>")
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
                let name_attr = match self.prop(node, "name") {
                    Some(Expr::Str(s)) | Some(Expr::Ident(s)) => format!(" name=\"{}\"", html_escape(s)),
                    _ => match self.prop(node, "bind") {
                        Some(Expr::Ident(st)) => format!(" name=\"{st}\""),
                        _ => String::new(),
                    },
                };
                let req_attr = if matches!(self.prop(node, "required"), Some(Expr::Bool(true))) { " required" } else { "" };
                let bind_attr = match self.prop(node, "bind") {
                    Some(Expr::Ident(st)) => format!(" data-sc-bind=\"{st}\""),
                    _ => String::new(),
                };
                let bg = self.prop(node, "bg").map(|e| self.css_val(e, "")).unwrap_or_else(|| if self.is_light() { "#FFFFFF".into() } else { "rgba(15,22,36,0.92)".into() });
                let fg = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("fg", "#F4F7FC"));
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" }));
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "12px".into());
                let tbd = if self.is_light() { "#CBD5E1" } else { "rgba(255,255,255,.16)" };
                let mot = self.motion_attrs(node);
                let wall = if is3d { format!("box-shadow:{};", make_slab_extrusion(depth, if self.is_light() { "#CBD5E1" } else { "#0F172A" }, &accent)) } else { String::new() };
                let attr3d = if is3d { format!(" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"") } else { String::new() };
                let xf = if is3d { "transform-style:preserve-3d;transform:perspective(950px) rotateX(var(--rx,4deg)) rotateY(var(--ry,-4deg));transition:transform .28s cubic-bezier(.2,1.3,.3,1);will-change:transform" } else { "" };
                self.css_rules.push(format!(
                    ".{cls}{{display:flex;flex-direction:column;gap:8px;width:100%;{xf}}}.{cls}:focus-within{{transform:perspective(950px) rotateX(0deg) rotateY(0deg) translateZ(16px)}}.{cls} .sc-ta{{width:100%;padding:12px 14px;border-radius:{radius};border:1px solid {tbd};background:{bg};color:{fg};font:500 14.5px/1.45 inherit;outline:none;resize:vertical;{wall}}}.{cls} .sc-ta:focus{{border-color:{accent}}}"
                ));
                format!("<label class=\"{cls}\"{attr3d}{mot}>{label_html}<textarea class=\"sc-ta\" rows=\"{rows}\" placeholder=\"{placeholder}\"{name_attr}{req_attr}{bind_attr}></textarea></label>")
            }
            "select" => {
                let is3d = self.is_3d(node);
                let depth = self.depth_px(node, 12);
                let tilt = self.tilt_deg(node, 7.0);
                let label_html = node.label.as_deref().map(|l| format!("<span class=\"sc-in-label\">{}</span>", html_escape(l))).unwrap_or_default();
                let name_attr = match self.prop(node, "name") {
                    Some(Expr::Str(s)) | Some(Expr::Ident(s)) => format!(" name=\"{}\"", html_escape(s)),
                    _ => match self.prop(node, "bind") {
                        Some(Expr::Ident(st)) => format!(" name=\"{st}\""),
                        _ => String::new(),
                    },
                };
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
                let bg = self.prop(node, "bg").map(|e| self.css_val(e, "")).unwrap_or_else(|| if self.is_light() { "#FFFFFF".into() } else { "rgba(15,22,36,0.95)".into() });
                let fg = self.prop(node, "color").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("fg", "#F4F7FC"));
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" }));
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "12px".into());
                let sbd = if self.is_light() { "#CBD5E1" } else { "rgba(255,255,255,.16)" };
                let (obg, ofg) = if self.is_light() { ("#FFFFFF", "#0F172A") } else { ("#0F1626", "#F5F8FF") };
                let mot = self.motion_attrs(node);
                let wall = if is3d { format!("box-shadow:{};", make_slab_extrusion(depth, if self.is_light() { "#CBD5E1" } else { "#0F172A" }, &accent)) } else { String::new() };
                let attr3d = if is3d { format!(" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"") } else { String::new() };
                let xf = if is3d { "transform-style:preserve-3d;transform:perspective(950px) rotateX(var(--rx,4deg)) rotateY(var(--ry,-4deg));transition:transform .28s cubic-bezier(.2,1.3,.3,1);will-change:transform" } else { "" };
                self.css_rules.push(format!(
                    ".{cls}{{display:flex;flex-direction:column;gap:6px;width:100%;{xf}}}.{cls} .sc-sel{{width:100%;padding:11px 14px;border-radius:{radius};border:1px solid {sbd};background:{bg};color:{fg};font:500 14.5px/1.3 inherit;outline:none;cursor:pointer;{wall}}}.{cls} .sc-sel:focus{{border-color:{accent}}}.{cls} option{{background:{obg};color:{ofg}}}"
                ));
                format!("<label class=\"{cls}\"{attr3d}{mot}>{label_html}<select class=\"sc-sel\"{name_attr}{bind_attr}>{opts_html}</select></label>")
            }
            "toggle" => {
                let is3d = self.is_3d(node);
                let label_html = node.label.as_deref().map(html_escape).unwrap_or_default();
                let bind_attr = match self.prop(node, "bind") {
                    Some(Expr::Ident(st)) => format!(" data-sc-bind-bool=\"{st}\""),
                    _ => String::new(),
                };
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" }));
                let mot = self.motion_attrs(node);
                let (tw_bg, tw_bd, tw_fg, tw_tr) = if self.is_light() {
                    ("#FFFFFF", "#CBD5E1", "#0F172A", "#E2E8F0")
                } else {
                    ("rgba(15,22,36,.8)", "rgba(255,255,255,.12)", "#E6EDF7", "rgba(255,255,255,.14)")
                };
                let wall = if is3d { format!("box-shadow:{};", make_slab_extrusion(6, if self.is_light() { "#CBD5E1" } else { "#0F172A" }, tw_bd)) } else { String::new() };
                self.css_rules.push(format!(
                    ".{cls}{{display:inline-flex;align-items:center;gap:12px;cursor:pointer;user-select:none;font:600 14.5px/1.2 inherit;color:{tw_fg};padding:8px 14px;border-radius:14px;background:{tw_bg};border:1px solid {tw_bd};{wall}}}.{cls} input{{position:absolute;opacity:0;pointer-events:none}}.{cls} .sc-sw-track{{position:relative;width:48px;height:26px;border-radius:999px;background:{tw_tr};border:1px solid {tw_bd};transition:background .22s ease}}.{cls} .sc-sw-knob{{position:absolute;top:2px;left:2px;width:20px;height:20px;border-radius:999px;background:#fff;box-shadow:0 2px 5px rgba(0,0,0,.22);transition:transform .28s cubic-bezier(.2,1.5,.3,1)}}.{cls} input:checked + .sc-sw-track{{background:{accent};border-color:{accent}}}.{cls} input:checked + .sc-sw-track .sc-sw-knob{{transform:translateX(22px)}}"
                ));
                format!("<label class=\"{cls}\"{mot}><input type=\"checkbox\"{bind_attr}><span class=\"sc-sw-track\"><span class=\"sc-sw-knob\"></span></span><span>{label_html}</span></label>")
            }
            "image" => {
                let is3d = self.is_3d(node);
                let depth = self.depth_px(node, 16);
                let tilt = self.tilt_deg(node, 14.0);
                let raw_src = match self.prop(node, "src") {
                    Some(Expr::Str(s)) => s.clone(),
                    _ => "".into(),
                };
                let src = html_escape(&self.resolve_asset(&raw_src));
                let alt = node.label.as_deref().map(html_escape).or_else(|| match self.prop(node, "alt") {
                    Some(Expr::Str(s)) => Some(html_escape(s)),
                    _ => None,
                }).unwrap_or_else(|| "Image".into());
                let ratio = self.prop(node, "ratio").map(|e| self.css_val(e, "")).unwrap_or_else(|| if is3d { "4/3".into() } else { "auto".into() });
                let fit = match self.prop(node, "fit") {
                    Some(Expr::Ident(s)) if s == "contain" => "contain",
                    Some(Expr::Str(s)) if s == "contain" => "contain",
                    _ => "cover",
                };
                let radius = self.prop(node, "radius").map(|e| self.css_val(e, "px")).unwrap_or_else(|| "20px".into());
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" }));
                let mot = self.motion_attrs(node);
                let max_w = self.prop(node, "maxWidth").map(|e| format!("max-width:{};", self.css_val(e, "px"))).unwrap_or_default();
                let depth_fx = matches!(self.prop(node, "depthEffect"), Some(Expr::Bool(true)));
                if is3d {
                    let wall = make_slab_extrusion(depth, if self.is_light() { "#CBD5E1" } else { "#0F172A" }, &accent);
                    let par_css = if depth_fx {
                        format!(".{cls} img{{width:100%;height:100%;object-fit:{fit};display:block;transform:scale(1.12) translate3d(calc((var(--lgx,50%) - 50%) * -0.18),calc((var(--lgy,50%) - 50%) * -0.18),0);transition:transform .22s ease-out}}")
                    } else {
                        format!(".{cls} img{{width:100%;height:100%;object-fit:{fit};display:block}}")
                    };
                    let par_attr = if depth_fx { " data-sc-depth-img=\"1\"" } else { "" };
                    self.css_rules.push(format!(
                        ".{cls}{{position:relative;width:100%;{max_w}aspect-ratio:{ratio};border-radius:{radius};overflow:hidden;transform-style:preserve-3d;transform:perspective(1000px) rotateX(calc(var(--rx,6deg) * var(--sc-depth,1))) rotateY(calc(var(--ry,-8deg) * var(--sc-depth,1)));box-shadow:{wall},0 0 42px color-mix(in srgb, {accent} 18%, transparent);border:1px solid rgba(255,255,255,.22);transition:transform .28s cubic-bezier(.2,1.25,.3,1);will-change:transform}}.{cls}:hover{{transform:perspective(1000px) rotateX(0deg) rotateY(0deg) translateZ(calc(34px * var(--sc-depth,1))) scale(calc(1 + 0.05 * var(--sc-depth,1)))}}{par_css}.{cls}::after{{content:'';position:absolute;inset:0;pointer-events:none;background:radial-gradient(circle at var(--lgx,var(--gx,35%)) var(--lgy,var(--gy,25%)),rgba(255,255,255,.32),transparent 52%);mix-blend-mode:screen}}"
                    ));
                    format!("<figure class=\"{cls}\" style=\"margin:0\" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"{par_attr}{data_id_attr}{mot}><img src=\"{src}\" alt=\"{alt}\"></figure>")
                } else {
                    self.css_rules.push(format!(".{cls}{{position:relative;width:100%;{max_w}aspect-ratio:{ratio};border-radius:{radius};overflow:hidden;margin:0}}.{cls} img{{width:100%;height:100%;object-fit:{fit};display:block}}"));
                    format!("<figure class=\"{cls}\"{data_id_attr}{mot}><img src=\"{src}\" alt=\"{alt}\"></figure>")
                }
            }
            "table" => {
                let is3d = self.is_3d(node);
                let depth = self.depth_px(node, 14);
                let tilt = self.tilt_deg(node, 5.0);
                let cell_mode = match self.prop(node, "cell") {
                    Some(Expr::Ident(s)) => s.as_str(),
                    Some(Expr::Str(s)) => s.as_str(),
                    _ => "zoom",
                };
                let variant = match self.prop(node, "variant") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => s.as_str(),
                    _ => "minimal",
                };
                let default_accent = if self.is_light() { "#2563EB" } else { "#60A5FA" };
                let accent = self.prop(node, "glow").map(|e| self.css_val(e, "")).unwrap_or_else(|| self.theme_get("accent", default_accent));
                let custom_bg = self.prop(node, "bg").map(|e| self.css_val(e, ""));
                let custom_fg = self.prop(node, "color").map(|e| self.css_val(e, ""));
                let custom_bd = self.prop(node, "border").map(|e| self.css_val(e, ""));
                let custom_rad = self.prop(node, "radius").map(|e| self.css_val(e, "px"));
                let custom_pad = self.prop(node, "pad").map(|e| self.css_val(e, "px"));
                let is_metric_str = |s: &str| -> bool {
                    let t = s.trim();
                    if t.is_empty() || t.len() > 14 { return false; }
                    let first_digit = t.chars().next().map(|c| c.is_ascii_digit() || c == '$' || c == '€' || c == '₽' || c == '+' || c == '-').unwrap_or(false);
                    first_digit && (t.ends_with('%') || t.ends_with('г') || t.ends_with("кг") || t.ends_with("ккал") || t.ends_with("ms") || t.ends_with("s") || t.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '.' | ' ' | '$' | '€' | '₽' | '+' | '-')))
                };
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
                let sortable = matches!(self.prop(node, "sortable"), Some(Expr::Bool(true)));
                let search_attr = match self.prop(node, "search") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => format!(" data-sc-table-search=\"{}\"", html_escape(s)),
                    _ => String::new(),
                };
                let sort_attr = if sortable { " data-sc-table-sort=\"1\"" } else { "" };
                let num_cols: Vec<bool> = (0..cols.len())
                    .map(|cidx| {
                        let mut seen = 0usize;
                        let mut all_num = true;
                        for ch in &node.children {
                            if ch.kind == "tr"
                                && let Some(p) = ch.props.get(cidx) {
                                    let s = match &p.value {
                                        Expr::Str(s) => s.clone(),
                                        other => self.css_val(other, ""),
                                    };
                                    if !s.trim().is_empty() {
                                        seen += 1;
                                        if !is_metric_str(&s) { all_num = false; }
                                    }
                                }
                        }
                        seen > 0 && all_num
                    })
                    .collect();
                let thead = if !cols.is_empty() {
                    let ths = cols
                        .iter()
                        .enumerate()
                        .map(|(idx, c)| {
                            let nc = if num_cols.get(idx).copied().unwrap_or(false) { " sc-num" } else { "" };
                            if sortable {
                                format!("<th data-sc-sort-col=\"{idx}\" aria-sort=\"none\" class=\"sc-th-sort{nc}\">{c} <span class=\"sc-sort-ind\">↕</span></th>")
                            } else if !nc.is_empty() {
                                format!("<th class=\"sc-num\">{c}</th>")
                            } else {
                                format!("<th>{c}</th>")
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("");
                    format!("<thead><tr>{ths}</tr></thead>")
                } else {
                    String::new()
                };
                let mut rows_html = String::new();
                for ch in &node.children {
                    if ch.kind == "tr" {
                        let mut tds = String::new();
                        for (cidx, p) in ch.props.iter().enumerate() {
                            let (_raw_txt, inner_html) = match &p.value {
                                Expr::Str(s) => {
                                    let (t, mb) = self.render_text(s);
                                    if let Some((id, expr)) = mb {
                                        self.bindings.push(Binding { id: id.clone(), attr: "text", expr });
                                        (s.clone(), format!("<span data-sc-id=\"{id}\">{t}</span>"))
                                    } else {
                                        (s.clone(), t)
                                    }
                                }
                                other => {
                                    let v = self.css_val(other, "");
                                    (v.clone(), html_escape(&v))
                                }
                            };
                            let num_cls = if num_cols.get(cidx).copied().unwrap_or(false) { " class=\"sc-num\"" } else { "" };
                            if is3d {
                                tds.push_str(&format!("<td data-sc-cell=\"1\"{num_cls}><div class=\"sc-cell-in\"><span class=\"sc-cell-tx\">{inner_html}</span></div></td>"));
                            } else {
                                tds.push_str(&format!("<td{num_cls}>{inner_html}</td>"));
                            }
                        }
                        rows_html.push_str(&format!("<tr>{tds}</tr>"));
                    }
                }
                let light_pal = self.is_light();
                let (def_bg, def_cell_bg, def_bd, def_th, def_fg, def_row_hov, def_wall) = if light_pal {
                    ("rgba(255,255,255,.88)", "rgba(15,23,42,.03)", "rgba(15,23,42,.12)", "#475569", "#0F172A", "rgba(15,23,42,.04)", "#CBD5E1")
                } else {
                    ("rgba(15,23,42,.82)", "rgba(255,255,255,.04)", "rgba(255,255,255,.12)", "#CBD5E1", "#F1F5F9", "rgba(255,255,255,.05)", "#0a1422")
                };
                let tbg = custom_bg.as_deref().unwrap_or(def_bg);
                let tfg = custom_fg.as_deref().unwrap_or(def_fg);
                let tbd = custom_bd.as_deref().unwrap_or(def_bd);
                let trad = custom_rad.as_deref().unwrap_or(if is3d { "18px" } else { "14px" });
                let tpad = custom_pad.as_deref().unwrap_or(if is3d { "13px 15px" } else { "14px 18px" });
                let mot = self.motion_attrs(node);
                if is3d {
                    let wall = make_slab_extrusion(depth, def_wall, &accent);
                    let cell_hover_xf = match cell_mode {
                        "shrink" => "perspective(900px) translateZ(calc(-24px * var(--sc-depth,1))) scale(calc(1 - 0.10 * var(--sc-depth,1)))",
                        "float" => "perspective(900px) translateZ(calc(24px * var(--sc-depth,1))) rotateX(calc(var(--lrx,0deg) * var(--sc-depth,1))) rotateY(calc(var(--lry,0deg) * var(--sc-depth,1))) scale(calc(1 + 0.04 * var(--sc-depth,1)))",
                        _ => "perspective(900px) translateZ(calc(34px * var(--sc-depth,1))) rotateX(calc(var(--lrx,0deg) * var(--sc-depth,1))) rotateY(calc(var(--lry,0deg) * var(--sc-depth,1))) scale(calc(1 + 0.08 * var(--sc-depth,1)))",
                    };
                    let cell_bg = custom_bg.as_deref().unwrap_or(def_cell_bg);
                    let cell_hover_visual = format!(
                        "background:{tbg};border-color:{accent};box-shadow:0 16px 36px rgba(15,23,42,.18),0 0 24px color-mix(in srgb, {accent} 28%, transparent)"
                    );
                    let tx_hover_xf = match cell_mode {
                        "shrink" => "translateZ(calc(-8px * var(--sc-depth,1))) scale(0.92)",
                        _ => "translateZ(calc(14px * var(--sc-depth,1))) scale(1.04)",
                    };
                    self.css_rules.push(format!(
                        ".{cls}{{width:100%;border-radius:{trad};background:{tbg};color:{tfg};border:1px solid {tbd};padding:12px;transform-style:preserve-3d;transform:perspective(1200px) rotateX(calc(var(--rx,3deg) * var(--sc-depth,1))) rotateY(calc(var(--ry,-2deg) * var(--sc-depth,1)));box-shadow:{wall};will-change:transform;transition:transform .28s cubic-bezier(.2,1.25,.3,1)}}\
.{cls} table{{width:100%;border-collapse:separate;border-spacing:6px 8px;transform-style:preserve-3d;background:transparent}}\
.{cls} th{{text-align:left;padding:10px 14px;font-size:11px;letter-spacing:.08em;text-transform:uppercase;color:{def_th};font-weight:700}}\
.{cls} .sc-th-sort{{cursor:pointer;user-select:none;white-space:nowrap}}.{cls} .sc-sort-ind{{opacity:.5;font-size:10px;margin-left:4px}}.{cls} th[aria-sort=ascending] .sc-sort-ind,.{cls} th[aria-sort=descending] .sc-sort-ind{{opacity:1;color:{accent}}}\
.{cls} tbody tr{{transform-style:preserve-3d;background:transparent}}\
.{cls} td{{position:relative;padding:0;background:transparent;border:0;transform-style:preserve-3d;cursor:default}}\
.{cls} th.sc-num,.{cls} td.sc-num .sc-cell-in{{text-align:right;font-variant-numeric:tabular-nums}}\
.{cls} td .sc-cell-in{{padding:{tpad};font-size:14.5px;color:{tfg};border-radius:12px;background:{cell_bg};border:1px solid {tbd};transform-style:preserve-3d;transform-origin:center center;transition:transform .26s cubic-bezier(.18,1.3,.32,1),background .2s ease,box-shadow .24s ease,border-color .2s ease;will-change:transform}}\
.{cls} td .sc-cell-tx{{display:inline-block;transition:transform .26s cubic-bezier(.18,1.3,.32,1),color .2s ease;transform-origin:center center}}\
.{cls} td:hover{{z-index:18}}\
.{cls} td:hover .sc-cell-in{{transform:{cell_hover_xf};{cell_hover_visual}}}\
.{cls} td:hover .sc-cell-tx{{transform:{tx_hover_xf};color:{tfg}}}\
.{cls} td:first-child .sc-cell-in{{font-weight:700;color:{tfg}}}\
.{cls} td:last-child .sc-cell-in{{color:{accent};font-weight:600}}\
[data-sc-hdr-theme=light] .{cls}{{background:rgba(255,255,255,.92);color:#0F172A;border-color:rgba(15,23,42,.12)}}[data-sc-hdr-theme=light] .{cls} th{{color:#475569}}[data-sc-hdr-theme=light] .{cls} td .sc-cell-in,[data-sc-hdr-theme=light] .{cls} td:first-child .sc-cell-in{{color:#0F172A;background:rgba(15,23,42,.03);border-color:rgba(15,23,42,.09)}}"
                    ));
                    format!("<div class=\"{cls}\" data-sc-3d=\"slab\" data-sc-tilt=\"{tilt}\"{sort_attr}{search_attr}{data_id_attr}{mot}><table>{thead}<tbody>{rows_html}</tbody></table></div>")
                } else {
                    let (wrap_bg, wrap_bd, wrap_rad, th_bg, stripe_css) = match variant {
                        "cards" => (tbg, format!("1px solid {tbd}"), trad, def_row_hov, String::new()),
                        "striped" => (tbg, format!("1px solid {tbd}"), trad, def_row_hov, format!(".{cls} tbody tr:nth-child(even){{background:{def_row_hov}}}")),
                        _ => (custom_bg.as_deref().unwrap_or("transparent"), "0".to_string(), "0", "transparent", String::new()),
                    };
                    let th_bd = if variant == "minimal" { format!("border-bottom:1.5px solid {tbd};") } else { format!("border-bottom:1px solid {tbd};") };
                    self.css_rules.push(format!(
                        ".{cls}{{width:100%;overflow-x:auto;border-radius:{wrap_rad};border:{wrap_bd};background:{wrap_bg};color:{tfg}}}\
.{cls} table{{width:100%;border-collapse:collapse;background:transparent}}\
.{cls} thead{{background:{th_bg}}}\
.{cls} tbody tr{{background:transparent;transition:background .15s ease}}\
.{cls} tbody tr:hover{{background:{def_row_hov}}}\
{stripe_css}\
.{cls} th,.{cls} td{{text-align:left;padding:{tpad};border-bottom:1px solid {tbd};background:transparent;color:{tfg};font-size:15px;font-variant-numeric:tabular-nums}}\
.{cls} tbody tr:last-child td{{border-bottom:0}}\
.{cls} th{{font-size:11.5px;letter-spacing:.08em;text-transform:uppercase;color:{def_th};font-weight:700;{th_bd}}}\
.{cls} th.sc-num,.{cls} td.sc-num{{text-align:right;font-variant-numeric:tabular-nums;font-weight:600}}\
.{cls} td:first-child{{font-weight:600}}\
.{cls} .sc-th-sort{{cursor:pointer;user-select:none;white-space:nowrap}}.{cls} .sc-sort-ind{{opacity:.45;font-size:10px;margin-left:4px}}.{cls} th[aria-sort=ascending] .sc-sort-ind,.{cls} th[aria-sort=descending] .sc-sort-ind{{opacity:1;color:{accent}}}\
[data-sc-hdr-theme=light] .{cls}{{color:#0F172A;border-color:rgba(15,23,42,.12)}}[data-sc-hdr-theme=light] .{cls} th{{color:#475569;border-color:rgba(15,23,42,.16)}}[data-sc-hdr-theme=light] .{cls} td{{color:#0F172A;border-color:rgba(15,23,42,.10)}}[data-sc-hdr-theme=light] .{cls} tbody tr:hover{{background:rgba(15,23,42,.04)}}"
                    ));
                    format!("<div class=\"{cls}\" data-sc-table-variant=\"{variant}\"{sort_attr}{search_attr}{data_id_attr}{mot}><table>{thead}<tbody>{rows_html}</tbody></table></div>")
                }
            }
            "text" => {
                decls.push(if self.is_light() {
                    "line-height:1.62;margin:0".into()
                } else {
                    "line-height:1.55;margin:0;text-shadow:0 2px 16px rgba(0,0,0,0.5)".into()
                });
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or(""));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                data_id_attr.push_str(&self.motion_attrs(node));
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<p class=\"{cls}\"{data_id_attr}>{html_text}</p>")
            }
            "badge" => {
                decls.push("display:inline-flex;align-items:center;width:fit-content;padding:5px 11px;font-size:11px;font-weight:700;letter-spacing:0.08em;text-transform:uppercase".into());
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or(""));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                data_id_attr.push_str(&self.motion_attrs(node));
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<span class=\"{cls}\"{data_id_attr}>{html_text}</span>")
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
                let safe_state: String = state_name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                let safe_state = if safe_state.is_empty() { "paint".to_string() } else { safe_state };
                for (idx, col) in colors.iter().enumerate() {
                    let safe_col = html_escape(&col.replace([';', '"', '\'', '<', '>', '{', '}'], ""));
                    let id = self.fresh_id("sw");
                    self.handlers.push((id.clone(), format!("S.{safe_state} = {idx};")));
                    btns.push_str(&format!(
                        "<button type=\"button\" class=\"sc-swatch\" data-sc-id=\"{id}\" data-sc-sw-state=\"{safe_state}\" data-sc-sw-idx=\"{idx}\" data-sc-sw-color=\"{safe_col}\" style=\"background:{safe_col}\" aria-label=\"Color {safe_col}\"></button>"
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
                let refresh_js = match self.prop(node, "refresh") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => format!("reloadFetch(\"{}\"); ", json_escape(s)),
                    _ => String::new(),
                };
                let analytics_js = match self.prop(node, "analytics") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "open" => "openAnalytics(); ".to_string(),
                    _ => String::new(),
                };
                let call_js = match self.prop(node, "call") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) => format!("callApi(\"{}\"); ", json_escape(s)),
                    _ => String::new(),
                };
                if !node.on_click.is_empty() || !refresh_js.is_empty() || !analytics_js.is_empty() || !call_js.is_empty() {
                    let id = self.ensure_id(&mut data_id_attr);
                    let body = format!("{refresh_js}{call_js}{analytics_js}{}", self.stmts_to_js(&node.on_click));
                    self.handlers.push((id.clone(), body));
                    data_id_attr.push_str(&format!(" data-sc-click-id=\"{id}\""));
                }
                let track_attr = match self.prop(node, "track") {
                    Some(Expr::Str(s)) | Some(Expr::Ident(s)) => format!(" data-sc-track=\"{}\"", html_escape(s)),
                    _ => String::new(),
                };
                let (html_text, maybe_bind) = self.render_text(node.label.as_deref().unwrap_or("Button"));
                if let Some((_bid, expr)) = maybe_bind {
                    let id = self.ensure_id(&mut data_id_attr);
                    self.bindings.push(Binding { id, attr: "text", expr });
                }
                let btn_type = match self.prop(node, "type") {
                    Some(Expr::Ident(s)) if s == "submit" => "submit",
                    Some(Expr::Str(s)) if s == "submit" => "submit",
                    _ => "button",
                };
                self.css_rules.push(format!(".{cls}{{{}}}{extra_css}", decls.join(";")));
                format!("<button type=\"{btn_type}\" class=\"{cls}\"{track_attr}{data_id_attr}>{html_text}</button>")
            }
            "stage" => {
                let stage_id = self.fresh_id("stage");
                let fullscreen = matches!(node.label.as_deref(), Some("fullscreen"));
                let backdrop = matches!(node.label.as_deref(), Some("backdrop"));
                let bg_transparent = matches!(self.prop(node, "alpha"), Some(Expr::Bool(true)))
                    || matches!(self.prop(node, "bg"), Some(Expr::Ident(s)) if s == "transparent")
                    || matches!(self.prop(node, "bg"), Some(Expr::Str(s)) if s == "transparent")
                    || backdrop;
                let explicit_bg = match self.prop(node, "bg") {
                    Some(Expr::Ident(s)) if s == "transparent" => None,
                    Some(Expr::Str(s)) if s == "transparent" => None,
                    Some(e) => Some(self.css_val(e, "")),
                    None => None,
                };
                let env_mode = match self.prop(node, "env") {
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "light" || s == "softbox" => 1u8,
                    Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "dark" => 0u8,
                    _ => if self.is_light() || (bg_transparent && self.is_light()) { 1u8 } else { 0u8 },
                };
                if fullscreen {
                    self.has_fullscreen_stage = true;
                    decls.push("position:fixed;inset:0;width:100vw;height:100vh;z-index:1;overflow:hidden".into());
                } else if backdrop {
                    decls.push("position:fixed;inset:0;width:100vw;height:100vh;z-index:1;overflow:hidden;pointer-events:none;background:transparent".into());
                } else {
                    let ratio = match self.prop(node, "ratio") {
                        Some(Expr::Str(s)) => s.clone(),
                        Some(e) => self.css_val(e, ""),
                        None => "1".into(),
                    };
                    let bg_css = if bg_transparent {
                        "background:transparent".to_string()
                    } else if let Some(b) = explicit_bg {
                        format!("background:{b}")
                    } else if self.is_light() {
                        "background:radial-gradient(circle at 50% 42%,rgba(15,23,42,0.04),rgba(241,245,249,0) 70%)".to_string()
                    } else {
                        "background:radial-gradient(circle at 50% 42%,color-mix(in srgb, var(--sc-accent,#38BDF8) 14%, transparent),rgba(8,11,18,0) 68%)".to_string()
                    };
                    decls.push(format!("position:relative;width:100%;flex:1 1 360px;aspect-ratio:{ratio};min-height:300px;border-radius:28px;overflow:hidden;{bg_css}"));
                }

                let idle_float = matches!(self.prop(node, "idle"), Some(Expr::Ident(s)) | Some(Expr::Str(s)) if s == "float")
                    || matches!(self.prop(node, "float"), Some(Expr::Bool(true)));
                let tilt_amt = match self.prop(node, "tilt") {
                    Some(Expr::Bool(true)) => 0.22,
                    Some(Expr::Number(n, _)) => (*n).clamp(0.0, 1.0),
                    _ => 0.0,
                };
                let instances = self.prop(node, "instances").and_then(expr_num).map(|n| (n.round() as u32).clamp(1, 5)).unwrap_or(1);
                let mut spec = StageSpec {
                    id: stage_id.clone(),
                    fullscreen,
                    backdrop,
                    alpha: bg_transparent,
                    env_mode,
                    idle_float,
                    tilt_amt,
                    instances,
                    mesh: "watch".into(),
                    rot_y_expr: "SIG.scroll * 180".into(),
                    rot_x_expr: "SIG.py * 12".into(),
                    scale_expr: "1.0".into(),
                    color_expr: format!("\"{}\"", self.theme_get("accent", if self.is_light() { "#2563EB" } else { "#38BDF8" })),
                    variant_expr: None,
                    paint_expr: None,
                    lights_expr: None,
                    spin_expr: None,
                    explode_expr: None,
                    model_url: None,
                    fit_auto: false,
                    stiffness: 140.0,
                    damping: 20.0,
                    fov: 35.0,
                    cam_pos: [0.0, 0.35, 3.8],
                    cam_target: [0.0, 0.52, 0.0],
                    light_intensity: if env_mode == 1 { 0.96 } else { 1.25 },
                    exposure: self.prop(node, "exposure").and_then(expr_num).unwrap_or(1.12),
                    bloom: if bg_transparent { 0.0 } else { 0.32 },
                    vignette: if bg_transparent { 0.0 } else { 0.30 },
                    grain: if bg_transparent { 0.0 } else { 0.022 },
                    grade_expr: "0".into(),
                    floor_mode: match self.prop(node, "floor") {
                        Some(Expr::Ident(s)) if s == "grid" => 1,
                        Some(Expr::Ident(s)) if s == "shadow-catcher" => 2,
                        Some(Expr::Ident(s)) if s == "void" => 3,
                        _ => if bg_transparent { 3 } else { 0 },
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
                            if matches!(self.prop(child, "fit"), Some(Expr::Ident(s)) if s == "auto") {
                                spec.fit_auto = true;
                            }
                            if let Some(Expr::Tuple(t)) = self.prop(child, "pos")
                                && t.len() == 3 {
                                    spec.cam_pos = [
                                        expr_num(&t[0]).unwrap_or(0.0),
                                        expr_num(&t[1]).unwrap_or(0.35),
                                        expr_num(&t[2]).unwrap_or(3.8),
                                    ];
                                }
                            if let Some(Expr::Tuple(t)) = self.prop(child, "target")
                                && t.len() == 3 {
                                    spec.cam_target = [
                                        expr_num(&t[0]).unwrap_or(0.0),
                                        expr_num(&t[1]).unwrap_or(0.52),
                                        expr_num(&t[2]).unwrap_or(0.0),
                                    ];
                                }
                        }
                        "light.studio" => {
                            if let Some(Expr::Number(i, _)) = self.prop(child, "intensity") {
                                spec.light_intensity = *i;
                            }
                        }
                        "post" => {
                            if let Some(e) = self.prop(child, "bloom")
                                && let Some(n) = expr_num(e) { spec.bloom = n; }
                            if let Some(e) = self.prop(child, "vignette")
                                && let Some(n) = expr_num(e) { spec.vignette = n; }
                            if let Some(e) = self.prop(child, "grain")
                                && let Some(n) = expr_num(e) { spec.grain = n; }
                            if let Some(e) = self.prop(child, "grade") {
                                spec.grade_expr = self.expr_to_js(e, false);
                            }
                        }
                        "mesh" | "model" | "assembly" => {
                            if let Some(l) = &child.label {
                                if child.kind == "model" && (l.ends_with(".glb") || l.ends_with(".gltf") || l.contains('/')) {
                                    spec.model_url = Some(l.clone());
                                }
                                spec.mesh = l.clone();
                            }
                            if let Some(Expr::Str(u)) = self.prop(child, "src") {
                                spec.model_url = Some(u.clone());
                            }
                            if let Some(e) = self.prop(child, "rotY") { spec.rot_y_expr = self.expr_to_js(e, true); }
                            if let Some(e) = self.prop(child, "rotX") { spec.rot_x_expr = self.expr_to_js(e, true); }
                            if let Some(e) = self.prop(child, "scale") { spec.scale_expr = self.expr_to_js(e, false); }
                            if let Some(e) = self.prop(child, "color") { spec.color_expr = self.expr_to_js(e, false); }
                            if let Some(e) = self.prop(child, "variant") { spec.variant_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(e) = self.prop(child, "paint") { spec.paint_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(e) = self.prop(child, "lights") { spec.lights_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(e) = self.prop(child, "spinning") { spec.spin_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(e) = self.prop(child, "explode") { spec.explode_expr = Some(self.expr_to_js(e, false)); }
                            if let Some(Expr::Call(n, args)) = self.prop(child, "motion")
                                && n == "spring" {
                                    spec.stiffness = prop_num(args, "stiffness").unwrap_or(140.0);
                                    spec.damping = prop_num(args, "damping").unwrap_or(20.0);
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
                                            follow: self.prop(sub, "follow").and_then(|e| match e {
                                                Expr::Ident(s) | Expr::Str(s) => Some(s.clone()),
                                                _ => None,
                                            }),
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
                                            if let Expr::Tuple(pair) = it
                                                && pair.len() == 2 {
                                                    profile.push([expr_num(&pair[0]).unwrap_or(0.0), expr_num(&pair[1]).unwrap_or(0.0)]);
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
                                    let follow = self.prop(sub, "follow").and_then(|e| match e {
                                        Expr::Ident(s) | Expr::Str(s) => Some(s.clone()),
                                        _ => None,
                                    });
                                    let map_url = self.prop(sub, "map").or_else(|| self.prop(sub, "texture")).and_then(|e| match e {
                                        Expr::Str(s) => Some(self.resolve_asset(s)),
                                        _ => None,
                                    });
                                    let rough_map_url = self.prop(sub, "roughnessMap").or_else(|| self.prop(sub, "mrMap")).and_then(|e| match e {
                                        Expr::Str(s) => Some(self.resolve_asset(s)),
                                        _ => None,
                                    });
                                    let bump_map_url = self.prop(sub, "bumpMap").or_else(|| self.prop(sub, "normalMap")).and_then(|e| match e {
                                        Expr::Str(s) => Some(self.resolve_asset(s)),
                                        _ => None,
                                    });
                                    let bump_scale = self.prop(sub, "bumpScale").or_else(|| self.prop(sub, "normalScale")).and_then(expr_num).unwrap_or(0.65);
                                    let radius = self.prop(sub, "radius").and_then(expr_num).unwrap_or(0.11);
                                    let coils = self.prop(sub, "coils").and_then(expr_num).unwrap_or(2.0);
                                    let orbit = self.prop(sub, "orbit").and_then(expr_num).unwrap_or(0.92);
                                    let only_hero = matches!(self.prop(sub, "onlyHero"), Some(Expr::Bool(true)))
                                        || matches!(self.prop(sub, "perInstance"), Some(Expr::Bool(false)));
                                    let cap_map_url = self.prop(sub, "capMap").or_else(|| self.prop(sub, "lidMap")).and_then(|e| match e {
                                        Expr::Str(s) => Some(self.resolve_asset(s)),
                                        _ => None,
                                    });
                                    let ribbon_width = self.prop(sub, "width").and_then(expr_num).unwrap_or(if op == "splash" { 1.85 } else { 1.05 });
                                    spec.shapes.push(ShapeSpec { name: sname, op, profile, segments, subdiv, bevel, size, pos, mirror_x, radial, material, opacity, color_expr, follow, map_url, rough_map_url, bump_map_url, bump_scale, radius, coils, orbit, only_hero, cap_map_url, ribbon_width });
                                }
                            }
                        }
                        _ => {}
                    }
                }

                let drop_msg = if self.lang == "ru" {
                    "Отпусти .glb модель из Blender / Blender MCP"
                } else {
                    "Drop a .glb model from Blender / Blender MCP"
                };
                let hint_prop = self.prop(node, "hint");
                let hud = if fullscreen {
                    format!("<div class=\"sc-hud\" data-sc-hud=\"1\"><span class=\"sc-hud-dot\"></span><span data-sc-hud-text=\"1\">STUDIO · PROCEDURAL CAR</span></div><div class=\"sc-parts\" data-sc-parts=\"1\" hidden></div><div class=\"sc-drop\" data-sc-drop=\"1\">{drop_msg}</div>")
                } else if backdrop || matches!(hint_prop, Some(Expr::Bool(false))) {
                    String::new()
                } else if let Some(Expr::Str(custom_hint)) = hint_prop {
                    format!("<div class=\"sc-stage-hint\">{}</div>", html_escape(custom_hint))
                } else {
                    "<div class=\"sc-stage-hint\">drag / scroll</div>".to_string()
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
        if let Some(Expr::Str(r)) = self.prop(node, "ref").or_else(|| self.prop(node, "id")) {
            out.push_str(&format!(" data-sc-ref=\"{}\"", html_escape(r)));
        } else if let Some(Expr::Ident(r)) = self.prop(node, "ref").or_else(|| self.prop(node, "id")) {
            out.push_str(&format!(" data-sc-ref=\"{}\"", html_escape(r)));
        }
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
        if let Some(p) = self.prop(node, "revealAt").and_then(expr_num) {
            let p_clamp = p.clamp(0.0, 1.0);
            out.push_str(&format!(" data-sc-reveal-at=\"{p_clamp:.3}\""));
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
        let mut has_state_interp = false;
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '{' {
                let mut name = String::new();
                let mut closed = false;
                while let Some(&nc) = chars.peek() {
                    if nc == '}' { chars.next(); closed = true; break; }
                    name.push(nc);
                    chars.next();
                }
                let trimmed = name.trim();
                let is_ident_or_member = closed
                    && !trimmed.is_empty()
                    && trimmed.split('.').all(|seg| {
                        !seg.is_empty()
                            && seg.chars().enumerate().all(|(i, ch)| {
                                ch.is_ascii_alphanumeric() || ch == '_' || (i > 0 && ch == '-')
                            })
                            && !seg.starts_with(|ch: char| ch.is_ascii_digit())
                    });
                if !is_ident_or_member {
                    let lit = if closed { format!("{{{name}}}") } else { format!("{{{name}") };
                    init_html.push_str(&html_escape(&lit));
                    for ch in lit.chars() {
                        if ch == '`' || ch == '\\' || ch == '$' { js_tpl.push('\\'); }
                        js_tpl.push(ch);
                    }
                    continue;
                }
                if let Some(alias) = &self.for_alias {
                    if let Some(field) = trimmed.strip_prefix(&format!("{alias}.")) {
                        init_html.push_str(&format!("<span data-sc-item-field=\"{}\"></span>", html_escape(field)));
                        continue;
                    }
                    if trimmed == alias {
                        init_html.push_str("<span data-sc-item-field=\".\"></span>");
                        continue;
                    }
                }
                has_state_interp = true;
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
        if !has_state_interp {
            return (init_html, None);
        }
        let id = self.fresh_id("tx");
        (init_html, Some((id, js_tpl)))
    }

    fn css_pad(&self, expr: &Expr) -> String {
        match expr {
            Expr::Tuple(items) => items.iter().map(|i| self.css_val(i, "px")).collect::<Vec<_>>().join(" "),
            other => self.css_val(other, "px"),
        }
    }

    fn is_dynamic(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Ternary { .. } | Expr::UnaryNot(_) => true,
            Expr::Binary(op, a, b) => {
                matches!(
                    op,
                    BinOp::Eq
                        | BinOp::Neq
                        | BinOp::Lt
                        | BinOp::Gt
                        | BinOp::LtEq
                        | BinOp::GtEq
                        | BinOp::And
                        | BinOp::Or
                ) || self.is_dynamic(a)
                    || self.is_dynamic(b)
            }
            Expr::Ident(name) => self.state_names.contains(name),
            Expr::UnaryNeg(e) => self.is_dynamic(e),
            _ => false,
        }
    }

    fn eval_static_bool(&self, expr: &Expr) -> Option<bool> {
        match expr {
            Expr::Bool(b) => Some(*b),
            Expr::Ident(name) => self.states.iter().find(|(k, _)| k == name).and_then(|(_, v)| match v.as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            }),
            Expr::UnaryNot(inner) => self.eval_static_bool(inner).map(|b| !b),
            Expr::Binary(op, a, b) => {
                if let (Some(na), Some(nb)) = (self.eval_static_num(a), self.eval_static_num(b)) {
                    return match op {
                        BinOp::Eq => Some((na - nb).abs() < 1e-9),
                        BinOp::Neq => Some((na - nb).abs() >= 1e-9),
                        BinOp::Lt => Some(na < nb),
                        BinOp::Gt => Some(na > nb),
                        BinOp::LtEq => Some(na <= nb),
                        BinOp::GtEq => Some(na >= nb),
                        _ => None,
                    };
                }
                if let (Some(sa), Some(sb)) = (self.eval_static_str(a), self.eval_static_str(b)) {
                    return match op {
                        BinOp::Eq => Some(sa == sb),
                        BinOp::Neq => Some(sa != sb),
                        _ => None,
                    };
                }
                None
            }
            _ => None,
        }
    }

    fn eval_static_num(&self, expr: &Expr) -> Option<f64> {
        match expr {
            Expr::Number(n, _) => Some(*n),
            Expr::Ident(name) => self.states.iter().find(|(k, _)| k == name).and_then(|(_, v)| v.parse::<f64>().ok()),
            _ => None,
        }
    }

    fn eval_static_str(&self, expr: &Expr) -> Option<String> {
        match expr {
            Expr::Str(s) => Some(s.clone()),
            Expr::Ident(name) => self.states.iter().find(|(k, _)| k == name).and_then(|(_, v)| {
                v.strip_prefix('"').and_then(|x| x.strip_suffix('"')).map(|x| x.to_string())
            }),
            _ => None,
        }
    }

    fn is_initially_false(&self, expr: &Expr) -> bool {
        matches!(self.eval_static_bool(expr), Some(false))
    }

    fn resolve_href(&self, raw: &str) -> String {
        if !is_safe_url(raw) {
            return "#".to_string();
        }
        if raw.starts_with("http://")
            || raw.starts_with("https://")
            || raw.starts_with("mailto:")
            || raw.starts_with("tel:")
            || raw.starts_with('#')
            || raw.starts_with("./")
            || raw.starts_with("../")
        {
            return raw.to_string();
        }
        if raw == "/" {
            return if self.rel_prefix.is_empty() { "./".to_string() } else { format!("{}index.html", self.rel_prefix) };
        }
        if let Some(rest) = raw.strip_prefix('/') {
            let clean = rest.trim_matches('/');
            if clean == "404" || clean == "404.html" {
                return format!("{}404.html", self.rel_prefix);
            }
            return format!("{}{clean}/", self.rel_prefix);
        }
        raw.to_string()
    }

    fn resolve_asset(&self, raw: &str) -> String {
        if !is_safe_url(raw) {
            return String::new();
        }
        if raw.is_empty()
            || raw.starts_with("http://")
            || raw.starts_with("https://")
            || raw.starts_with("data:")
            || raw.starts_with('/')
            || raw.starts_with("../")
        {
            return raw.to_string();
        }
        format!("{}{}", self.rel_prefix, raw)
    }

    fn css_bg_val(&self, expr: &Expr) -> String {
        match expr {
            Expr::Str(s) if is_css_func(s) => s.clone(),
            Expr::Ternary { else_expr, .. } => self.css_bg_val(else_expr),
            other => self.css_val(other, ""),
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
            Expr::Str(s) if is_css_func(s) => s.clone(),
            Expr::Str(s) => format!("\"{s}\""),
            Expr::Color(c) => c.clone(),
            Expr::Number(n, u) => {
                let unit = if u.is_empty() { default_unit } else { u.as_str() };
                format!("{}{unit}", fmt_num(*n))
            }
            Expr::Bool(b) => b.to_string(),
            Expr::Ident(id) => id.clone(),
            Expr::Member(obj, field) if obj == "theme" => self.theme_get(field, "#fff"),
            Expr::Call(name, args)
                if matches!(
                    name.as_str(),
                    "rgba" | "rgb" | "hsl" | "hsla" | "linear-gradient" | "radial-gradient" | "conic-gradient" | "calc" | "clamp" | "min" | "max" | "var"
                ) =>
            {
                let vals: Vec<String> = args.iter().map(|a| self.css_val(&a.value, "")).collect();
                format!("{name}({})", vals.join(","))
            }
            Expr::Binary(BinOp::Div, a, b) => format!("{}/{}", self.css_val(a, ""), self.css_val(b, "")),
            Expr::Binary(BinOp::Mul, a, b) => format!("calc({} * {})", self.css_val(a, default_unit), self.css_val(b, "")),
            Expr::Binary(BinOp::Add, a, b) => format!("calc({} + {})", self.css_val(a, default_unit), self.css_val(b, default_unit)),
            Expr::Binary(BinOp::Sub, a, b) => format!("calc({} - {})", self.css_val(a, default_unit), self.css_val(b, default_unit)),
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
                "theme" => format!("\"{}\"", json_escape(&self.theme_get(field, "#38BDF8"))),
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
                let sym = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Eq => "===",
                    BinOp::Neq => "!==",
                    BinOp::Lt => "<",
                    BinOp::Gt => ">",
                    BinOp::LtEq => "<=",
                    BinOp::GtEq => ">=",
                    BinOp::And => "&&",
                    BinOp::Or => "||",
                };
                format!("({} {sym} {})", self.expr_to_js(a, _strip_deg), self.expr_to_js(b, _strip_deg))
            }
            Expr::List(items) | Expr::Tuple(items) => {
                let vals: Vec<String> = items.iter().map(|i| self.expr_to_js(i, _strip_deg)).collect();
                format!("[{}]", vals.join(", "))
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
            .map(|s| match s.op {
                StmtOp::Assign => format!("S.{} = {};", s.target, self.expr_to_js(&s.value, false)),
                StmtOp::AddAssign => format!("S.{} += {};", s.target, self.expr_to_js(&s.value, false)),
                StmtOp::SubAssign => format!("S.{} -= {};", s.target, self.expr_to_js(&s.value, false)),
                StmtOp::Push => {
                    let v = self.expr_to_js(&s.value, false);
                    format!("{{ const _v = {v}; if (_v !== \"\" && _v != null) S.{} = Array.isArray(S.{}) ? [...S.{}, _v] : [_v]; }}", s.target, s.target, s.target)
                }
                StmtOp::Remove => {
                    let idx = self.expr_to_js(&s.value, false);
                    format!("if (Array.isArray(S.{})) {{ const _i = Number({idx}); S.{} = S.{}.filter((_, _k) => _k !== _i); }}", s.target, s.target, s.target)
                }
                StmtOp::Pop => format!("if (Array.isArray(S.{})) S.{} = S.{}.slice(0, -1);", s.target, s.target, s.target),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

pub fn build_to_dir(program: &Program, out_dir: &Path) -> Result<BuildStats, String> {
    build_to_dir_with_backend(program, out_dir, "auto")
}

fn meta_str<'a>(program: &'a Program, key: &str) -> Option<&'a str> {
    program.meta.iter().find(|p| p.name == key).and_then(|p| match &p.value {
        Expr::Str(s) => Some(s.as_str()),
        _ => None,
    })
}

fn meta_bool(program: &Program, key: &str) -> bool {
    program.meta.iter().any(|p| p.name == key && matches!(p.value, Expr::Bool(true)))
}

fn render_md_inline(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        // Inline code `...`
        if chars[i] == '`'
            && let Some(rel) = chars[i + 1..].iter().position(|&c| c == '`') {
                let inner: String = chars[i + 1..i + 1 + rel].iter().collect();
                out.push_str(&format!("<code>{}</code>", html_escape(&inner)));
                i += rel + 2;
                continue;
            }
        // Link [text](url)
        if chars[i] == '['
            && let Some(close_br) = chars[i + 1..].iter().position(|&c| c == ']') {
                let after = i + 1 + close_br + 1;
                if after < chars.len() && chars[after] == '('
                    && let Some(close_p) = chars[after + 1..].iter().position(|&c| c == ')') {
                        let txt: String = chars[i + 1..i + 1 + close_br].iter().collect();
                        let url: String = chars[after + 1..after + 1 + close_p].iter().collect();
                        let safe = if is_safe_url(&url) { url } else { "#".to_string() };
                        let rel = if safe.starts_with("http://") || safe.starts_with("https://") {
                            " target=\"_blank\" rel=\"noopener noreferrer\""
                        } else {
                            ""
                        };
                        out.push_str(&format!("<a href=\"{}\"{rel}>{}</a>", html_escape(&safe), html_escape(&txt)));
                        i = after + 1 + close_p + 1;
                        continue;
                    }
            }
        // Bold **...** (allows nested `inline code`, *italic*, and links)
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*'
            && let Some(rel) = chars[i + 2..].windows(2).position(|w| w == ['*', '*']) {
                let inner: String = chars[i + 2..i + 2 + rel].iter().collect();
                out.push_str(&format!("<strong>{}</strong>", render_md_inline(&inner)));
                i += rel + 4;
                continue;
            }
        // Italic *...*
        if chars[i] == '*'
            && let Some(rel) = chars[i + 1..].iter().position(|&c| c == '*') {
                let inner: String = chars[i + 1..i + 1 + rel].iter().collect();
                out.push_str(&format!("<em>{}</em>", render_md_inline(&inner)));
                i += rel + 2;
                continue;
            }
        let ch = chars[i];
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
        i += 1;
    }
    out
}

fn render_markdown_safe(src: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    let mut code_buf = String::new();
    let mut in_list = false;
    let mut para = String::new();
    let flush_para = |p: &mut String, o: &mut String| {
        let t = p.trim();
        if !t.is_empty() {
            o.push_str(&format!("<p>{}</p>", render_md_inline(t)));
        }
        p.clear();
    };
    let close_list = |l: &mut bool, o: &mut String| {
        if *l {
            o.push_str("</ul>");
            *l = false;
        }
    };
    for line in src.replace("\r\n", "\n").lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            flush_para(&mut para, &mut out);
            close_list(&mut in_list, &mut out);
            if in_code {
                out.push_str(&format!("<pre><code>{}</code></pre>", html_escape(&code_buf)));
                code_buf.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            if !code_buf.is_empty() { code_buf.push('\n'); }
            code_buf.push_str(line);
            continue;
        }
        if trimmed.is_empty() {
            flush_para(&mut para, &mut out);
            close_list(&mut in_list, &mut out);
            continue;
        }
        if trimmed == "---" || trimmed == "***" {
            flush_para(&mut para, &mut out);
            close_list(&mut in_list, &mut out);
            out.push_str("<hr>");
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("#### ") {
            flush_para(&mut para, &mut out); close_list(&mut in_list, &mut out);
            out.push_str(&format!("<h4>{}</h4>", render_md_inline(rest)));
        } else if let Some(rest) = trimmed.strip_prefix("### ") {
            flush_para(&mut para, &mut out); close_list(&mut in_list, &mut out);
            out.push_str(&format!("<h3>{}</h3>", render_md_inline(rest)));
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            flush_para(&mut para, &mut out); close_list(&mut in_list, &mut out);
            out.push_str(&format!("<h2>{}</h2>", render_md_inline(rest)));
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            flush_para(&mut para, &mut out); close_list(&mut in_list, &mut out);
            out.push_str(&format!("<h1>{}</h1>", render_md_inline(rest)));
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            flush_para(&mut para, &mut out); close_list(&mut in_list, &mut out);
            out.push_str(&format!("<blockquote>{}</blockquote>", render_md_inline(rest)));
        } else if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            flush_para(&mut para, &mut out);
            if !in_list { out.push_str("<ul>"); in_list = true; }
            out.push_str(&format!("<li>{}</li>", render_md_inline(rest)));
        } else {
            close_list(&mut in_list, &mut out);
            if !para.is_empty() { para.push(' '); }
            para.push_str(trimmed);
        }
    }
    if in_code {
        out.push_str(&format!("<pre><code>{}</code></pre>", html_escape(&code_buf)));
    }
    flush_para(&mut para, &mut out);
    close_list(&mut in_list, &mut out);
    out
}

fn is_safe_url(raw: &str) -> bool {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    if cleaned.is_empty() {
        return false;
    }
    if cleaned.starts_with('#') || cleaned.starts_with('?') || cleaned.starts_with('/') || cleaned.starts_with("./") || cleaned.starts_with("../") {
        return true;
    }
    if cleaned.starts_with("https://") || cleaned.starts_with("http://") || cleaned.starts_with("mailto:") || cleaned.starts_with("tel:") {
        return true;
    }
    if cleaned.starts_with("data:image/png;base64,")
        || cleaned.starts_with("data:image/jpeg;base64,")
        || cleaned.starts_with("data:image/jpg;base64,")
        || cleaned.starts_with("data:image/webp;base64,")
        || cleaned.starts_with("data:image/gif;base64,")
    {
        return true;
    }
    // Reject any other URI scheme (javascript:, vbscript:, data:text/html, data:image/svg, file:, etc.)
    if cleaned.contains(':') {
        return false;
    }
    true
}

fn route_to_paths(route: &str) -> (String, String, String) {
    let trimmed = route.trim();
    if trimmed.is_empty() || trimmed == "/" {
        return ("index.html".into(), "app.js".into(), "".into());
    }
    let clean: String = trimmed
        .split('/')
        .filter(|s| !s.is_empty() && *s != "." && *s != ".." && !s.contains('\\') && !s.contains(':'))
        .collect::<Vec<_>>()
        .join("/");
    if clean.is_empty() {
        return ("index.html".into(), "app.js".into(), "".into());
    }
    if clean == "404" || clean == "404.html" {
        return ("404.html".into(), "app-404.js".into(), "".into());
    }
    let depth = clean.split('/').count();
    let rel_prefix = "../".repeat(depth);
    (format!("{clean}/index.html"), format!("{clean}/app.js"), rel_prefix)
}

fn is_light_hex(bg: &str) -> bool {
    let h = bg.trim().trim_start_matches('#');
    let full = if h.len() == 3 {
        h.chars().flat_map(|c| [c, c]).collect::<String>()
    } else if h.len() >= 6 {
        h[..6].to_string()
    } else {
        return false;
    };
    let r = u8::from_str_radix(&full[0..2], 16).unwrap_or(0) as f32;
    let g = u8::from_str_radix(&full[2..4], 16).unwrap_or(0) as f32;
    let b = u8::from_str_radix(&full[4..6], 16).unwrap_or(0) as f32;
    (0.299 * r + 0.587 * g + 0.114 * b) > 160.0
}

fn build_use_tags(program: &Program, rel_prefix: &str) -> (String, String, String) {
    let mut head = String::new();
    let mut body = String::new();
    let mut init_js = String::new();
    for u in &program.uses {
        let get_u_str = |k: &str| u.props.iter().find(|p| p.name == k).and_then(|p| if let Expr::Str(s) = &p.value { Some(s.as_str()) } else { None });
        let integrity = get_u_str("integrity");
        let css_int = get_u_str("cssIntegrity").or(integrity).map(|i| format!(" integrity=\"{}\" crossorigin=\"anonymous\"", html_escape(i))).unwrap_or_default();
        let js_int = get_u_str("jsIntegrity").or(integrity).map(|i| format!(" integrity=\"{}\" crossorigin=\"anonymous\"", html_escape(i))).unwrap_or_default();
        let int_attr = integrity.map(|i| format!(" integrity=\"{}\" crossorigin=\"anonymous\"", html_escape(i))).unwrap_or_default();
        match u.source.to_lowercase().as_str() {
            "bootstrap" => {
                let bcss = get_u_str("cssIntegrity").map(|i| format!(" integrity=\"{}\" crossorigin=\"anonymous\"", html_escape(i))).unwrap_or_default();
                let bjs = get_u_str("jsIntegrity").or(integrity).map(|i| format!(" integrity=\"{}\" crossorigin=\"anonymous\"", html_escape(i))).unwrap_or_default();
                head.push_str(&format!("\n  <link rel=\"stylesheet\" href=\"https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css\"{bcss}>"));
                body.push_str(&format!("\n  <script src=\"https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/js/bootstrap.bundle.min.js\"{bjs} defer></script>"));
            }
            "bootstrap-icons" => {
                head.push_str(&format!("\n  <link rel=\"stylesheet\" href=\"https://cdn.jsdelivr.net/npm/bootstrap-icons@1.11.3/font/bootstrap-icons.min.css\"{css_int}>"));
            }
            "tailwind" => {
                head.push_str(&format!("\n  <script src=\"https://cdn.tailwindcss.com\"{js_int}></script>"));
            }
            "lucide" => {
                body.push_str(&format!("\n  <script src=\"https://unpkg.com/lucide@0.460.0/dist/umd/lucide.min.js\"{js_int} defer></script>"));
                init_js.push_str("  if (window.lucide && window.lucide.createIcons) { window.lucide.createIcons(); }\n");
            }
            "chart.js" | "charts" => {
                body.push_str(&format!("\n  <script src=\"https://cdn.jsdelivr.net/npm/chart.js@4.4.4/dist/chart.umd.min.js\"{js_int} defer></script>"));
                init_js.push_str(
                    "  if (window.Chart) {\n    document.querySelectorAll('[data-sc-chart]').forEach((cv) => {\n      if (cv.dataset.scChartInit) return;\n      try {\n        cv.dataset.scChartInit = '1';\n        const c = JSON.parse(cv.getAttribute('data-sc-chart'));\n        const tickCol = c.light ? '#64748b' : '#94a3b8';\n        const gridCol = c.light ? 'rgba(15,23,42,0.08)' : 'rgba(255,255,255,0.08)';\n        const bgCol = c.type === 'doughnut' || c.type === 'pie' ? ['#2563eb','#0ea5e9','#10b981','#f59e0b','#8b5cf6'] : (/^#[0-9a-f]{6}$/i.test(c.color) ? c.color + 'cc' : c.color);\n        new window.Chart(cv, { type: c.type, data: { labels: c.labels, datasets: [{ label: c.label, data: c.data, backgroundColor: bgCol, borderColor: c.color, borderWidth: 2, borderRadius: 8, tension: 0.35, fill: c.type === 'line' }] }, options: { responsive: true, maintainAspectRatio: false, plugins: { legend: { labels: { color: tickCol } } }, scales: (c.type === 'doughnut' || c.type === 'pie') ? {} : { x: { ticks: { color: tickCol }, grid: { color: gridCol } }, y: { ticks: { color: tickCol }, grid: { color: gridCol } } } } });\n      } catch (_) {}\n    });\n  }\n",
                );
            }
            "htmx" => {
                body.push_str(&format!("\n  <script src=\"https://unpkg.com/htmx.org@2.0.3\"{js_int} defer></script>"));
            }
            "alpine" => {
                body.push_str(&format!("\n  <script src=\"https://cdn.jsdelivr.net/npm/alpinejs@3.14.3/dist/cdn.min.js\"{js_int} defer></script>"));
            }
            "leaflet" => {
                let lcss = get_u_str("cssIntegrity").map(|i| format!(" integrity=\"{}\" crossorigin=\"anonymous\"", html_escape(i))).unwrap_or_default();
                let ljs = get_u_str("jsIntegrity").or(integrity).map(|i| format!(" integrity=\"{}\" crossorigin=\"anonymous\"", html_escape(i))).unwrap_or_default();
                head.push_str(&format!("\n  <link rel=\"stylesheet\" href=\"https://unpkg.com/leaflet@1.9.4/dist/leaflet.css\"{lcss}>"));
                body.push_str(&format!("\n  <script src=\"https://unpkg.com/leaflet@1.9.4/dist/leaflet.js\"{ljs} defer></script>"));
            }
            other => {
                if !is_safe_url(&u.source) { continue; }
                let url = if other.starts_with("http://") || other.starts_with("https://") || other.starts_with('/') {
                    u.source.clone()
                } else {
                    format!("{rel_prefix}{}", u.source)
                };
                if other.ends_with(".css") {
                    head.push_str(&format!("\n  <link rel=\"stylesheet\" href=\"{}\"{int_attr}>", html_escape(&url)));
                } else {
                    body.push_str(&format!("\n  <script src=\"{}\"{int_attr} defer></script>", html_escape(&url)));
                }
            }
        }
    }
    (head, body, init_js)
}

fn build_head_extra(program: &Program, title: &str, desc: &str, page_route: &str) -> String {
    let mut out = String::new();
    let base_url = meta_str(program, "url").map(|u| u.trim_end_matches('/'));
    let og_image = meta_str(program, "image");
    let favicon = meta_str(program, "favicon");
    let fonts = meta_str(program, "fonts");
    let full_url = base_url.map(|b| {
        if page_route == "/" || page_route.is_empty() {
            format!("{b}/")
        } else {
            format!("{b}/{}/", page_route.trim_matches('/'))
        }
    });
    if let Some(u) = &full_url
        && is_safe_url(u) {
            out.push_str(&format!("\n  <link rel=\"canonical\" href=\"{}\">", html_escape(u)));
        }
    out.push_str("\n  <meta property=\"og:type\" content=\"website\">");
    out.push_str(&format!("\n  <meta property=\"og:title\" content=\"{}\">", html_escape(title)));
    if !desc.is_empty() {
        out.push_str(&format!("\n  <meta property=\"og:description\" content=\"{}\">", html_escape(desc)));
    }
    if let Some(u) = &full_url
        && is_safe_url(u) {
            out.push_str(&format!("\n  <meta property=\"og:url\" content=\"{}\">", html_escape(u)));
        }
    if let Some(img) = og_image {
        if is_safe_url(img) {
            out.push_str(&format!("\n  <meta property=\"og:image\" content=\"{}\">", html_escape(img)));
            out.push_str("\n  <meta name=\"twitter:card\" content=\"summary_large_image\">");
        }
    } else {
        out.push_str("\n  <meta name=\"twitter:card\" content=\"summary\">");
    }
    if let Some(fav) = favicon
        && is_safe_url(fav) {
            out.push_str(&format!("\n  <link rel=\"icon\" href=\"{}\">", html_escape(fav)));
        }
    if let Some(fspec) = fonts {
        let mut fams = Vec::new();
        for part in fspec.split('|') {
            let p = part.trim();
            if p.is_empty() { continue; }
            let mut it = p.splitn(2, ':');
            let fam_raw: String = it.next().unwrap_or("").trim().chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_').collect();
            if fam_raw.is_empty() { continue; }
            let fam = fam_raw.replace(' ', "+");
            if let Some(w) = it.next() {
                let ws: String = w.trim().chars().filter(|c| c.is_ascii_digit() || *c == ',' || *c == ';' || *c == '.').collect();
                let ws = ws.replace(',', ";");
                if ws.is_empty() {
                    fams.push(format!("family={fam}"));
                } else {
                    fams.push(format!("family={fam}:wght@{ws}"));
                }
            } else {
                fams.push(format!("family={fam}"));
            }
        }
        if !fams.is_empty() {
            let href = html_escape(&format!("https://fonts.googleapis.com/css2?{}&display=swap", fams.join("&")));
            out.push_str("\n  <link rel=\"preconnect\" href=\"https://fonts.googleapis.com\">\n  <link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin>");
            out.push_str(&format!("\n  <link rel=\"stylesheet\" href=\"{href}\">"));
        }
    }
    out
}

fn props_to_json_obj(props: &[Prop]) -> String {
    let items: Vec<String> = props
        .iter()
        .map(|p| {
            let v = match &p.value {
                Expr::Str(s) => format!("\"{}\"", json_escape(s)),
                Expr::Number(n, _) => fmt_num(*n),
                Expr::Bool(b) => b.to_string(),
                Expr::Ident(s) => format!("\"{}\"", json_escape(s)),
                _ => "\"\"".into(),
            };
            format!("\"{}\":{v}", json_escape(&p.name))
        })
        .collect();
    format!("{{{}}}", items.join(","))
}

fn collect_form_prefixes(nodes: &[Node], out: &mut Vec<String>) {
    for n in nodes {
        if n.kind == "form"
            && let Some(p) = n.props.iter().find(|p| p.name == "state")
                && let Expr::Ident(s) | Expr::Str(s) = &p.value
                    && !out.contains(s) {
                        out.push(s.clone());
                    }
        if !n.children.is_empty() {
            collect_form_prefixes(&n.children, out);
        }
    }
}

fn build_analytics_adapters(program: &Program) -> String {
    let get_str = |k: &str| -> String {
        program
            .analytics
            .iter()
            .find(|p| p.name == k)
            .and_then(|p| if let Expr::Str(s) = &p.value { Some(s.clone()) } else { None })
            .unwrap_or_default()
    };
    let mut out = String::new();
    let plausible = get_str("plausible");
    if !plausible.is_empty() {
        out.push_str(&format!(
            "\n  <script defer data-domain=\"{}\" src=\"https://plausible.io/js/script.js\"></script>",
            html_escape(&plausible)
        ));
    }
    let umami = get_str("umami");
    if !umami.is_empty() {
        let host = {
            let h = get_str("umamiHost");
            if h.is_empty() || !is_safe_url(&h) { "https://cloud.umami.is".to_string() } else { h.trim_end_matches('/').to_string() }
        };
        out.push_str(&format!(
            "\n  <script defer src=\"{}/script.js\" data-website-id=\"{}\"></script>",
            html_escape(&host),
            html_escape(&umami)
        ));
    }
    let fathom = get_str("fathom");
    if !fathom.is_empty() {
        out.push_str(&format!(
            "\n  <script defer src=\"https://cdn.usefathom.com/script.js\" data-site=\"{}\"></script>",
            html_escape(&fathom)
        ));
    }
    let posthog = get_str("posthog");
    if !posthog.is_empty() {
        let host = {
            let h = get_str("posthogHost");
            if h.is_empty() || !is_safe_url(&h) { "https://us.i.posthog.com".to_string() } else { h.trim_end_matches('/').to_string() }
        };
        out.push_str(&format!(
            "\n  <script>(function(){{var k=\"{}\",h=\"{}\";window.__MAXEL_POSTHOG__={{key:k,host:h}};window.addEventListener(\"maxel:event\",function(e){{var d=e.detail||{{}};fetch(h+\"/capture/\",{{method:\"POST\",headers:{{\"Content-Type\":\"application/json\"}},body:JSON.stringify({{api_key:k,event:d.name||\"event\",distinct_id:\"anon\",properties:Object.assign({{$current_url:location.href}},d.data||{{}})}}),keepalive:true}}).catch(function(){{}});}});}})();</script>",
            json_escape(&posthog).replace("</", "<\\/"),
            json_escape(&host).replace("</", "<\\/")
        ));
    }
    out
}

fn build_analytics_cfg(program: &Program) -> (bool, String) {
    let enabled = !program.analytics.is_empty();
    let get_bool = |k: &str, d: bool| -> bool {
        program
            .analytics
            .iter()
            .find(|p| p.name == k)
            .and_then(|p| if let Expr::Bool(b) = p.value { Some(b) } else { None })
            .unwrap_or(d)
    };
    let get_str = |k: &str| -> String {
        program
            .analytics
            .iter()
            .find(|p| p.name == k)
            .and_then(|p| if let Expr::Str(s) = &p.value { Some(s.clone()) } else { None })
            .unwrap_or_default()
    };
    let cfg = format!(
        "{{\"enabled\":{enabled},\"storage\":{},\"endpoint\":\"{}\",\"console\":{},\"vitals\":{},\"scroll\":{},\"errors\":{},\"forms\":{},\"api\":{},\"outbound\":{},\"respectDnt\":{},\"overlay\":{}}}",
        get_bool("storage", enabled),
        json_escape(&get_str("endpoint")),
        get_bool("console", false),
        get_bool("vitals", enabled),
        get_bool("scroll", enabled),
        get_bool("errors", enabled),
        get_bool("forms", enabled),
        get_bool("api", enabled),
        get_bool("outbound", enabled),
        get_bool("respectDnt", true),
        get_bool("overlay", enabled)
    );
    (enabled, cfg)
}

pub fn build_to_dir_with_backend(program: &Program, out_dir: &Path, backend: &str) -> Result<BuildStats, String> {
    let (files, stats) = build_bundle_with_backend(program, backend)?;
    fs::create_dir_all(out_dir).map_err(|e| format!("Cannot create output dir: {e}"))?;
    for (rel, content) in files {
        let target = out_dir.join(&rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&target, content).map_err(|e| e.to_string())?;
    }
    Ok(stats)
}

pub fn compile_inline_html(program: &Program) -> Result<String, String> {
    let (files, _stats) = build_bundle_with_backend(program, "auto")?;
    let get = |name: &str| files.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str()).unwrap_or("");
    let esc_tag_end = |s: &str, tag: &str| -> String {
        let needle = format!("</{tag}");
        let lower = s.to_ascii_lowercase();
        let mut out = String::with_capacity(s.len());
        let mut last = 0;
        for (idx, _) in lower.match_indices(&needle) {
            out.push_str(&s[last..idx]);
            out.push_str("<\\/");
            out.push_str(&s[idx + 2..idx + 2 + tag.len()]);
            last = idx + 2 + tag.len();
        }
        out.push_str(&s[last..]);
        out
    };
    let esc_style = |s: &str| esc_tag_end(s, "style");
    let esc_script = |s: &str| esc_tag_end(s, "script");
    let mut html = get("index.html").to_string();
    if html.is_empty()
        && let Some((_, first)) = files.iter().find(|(k, _)| k.ends_with(".html")) {
            html = first.clone();
        }
    let css = esc_style(get("app.css"));
    let js = esc_script(get("app.js"));
    let rt = get("maxel-runtime.js");
    html = html.replace(
        "<link rel=\"stylesheet\" href=\"app.css\">",
        &format!("<style>{css}</style>"),
    );
    if !rt.is_empty() {
        html = html.replace(
            "<script src=\"maxel-runtime.js\" defer></script>",
            &format!("<script>{}</script>", esc_script(rt)),
        );
    }
    html = html.replace(
        "<script src=\"app.js\" defer></script>",
        &format!("<script>{js}</script>"),
    );
    let mini = get("mini3d.js");
    if !mini.is_empty() {
        html = html.replace(
            "<script src=\"mini3d.js\" defer></script>",
            &format!("<script>{}</script>", esc_script(mini)),
        );
    }
    let stage = get("stage.js");
    if !stage.is_empty() {
        html = html.replace(
            "<script src=\"stage.js\" defer></script>",
            &format!("<script>{}</script>", esc_script(stage)),
        );
    }
    let shader = get("shader.js");
    if !shader.is_empty() {
        html = html.replace(
            "<script src=\"shader.js\" defer></script>",
            &format!("<script>{}</script>", esc_script(shader)),
        );
    }
    Ok(html)
}

fn body_html_has_toggle(pages: &[(String, String, String, String, String, String, String)]) -> bool {
    pages.iter().any(|(_, _, _, _, body, _, _)| body.contains("data-sc-theme-toggle=\"1\""))
}

fn build_bundle_with_backend(program: &Program, backend: &str) -> Result<(Vec<(String, String)>, BuildStats), String> {
    let mut files: Vec<(String, String)> = Vec::new();
    if program.pages.is_empty() {
        return Err("No page declared".into());
    }
    let title = meta_str(program, "title").unwrap_or("Maxel App");
    let lang = meta_str(program, "lang").unwrap_or("en");
    let desc = meta_str(program, "description").unwrap_or("");
    let base_url = meta_str(program, "url").map(|u| u.trim_end_matches('/'));
    let (_an_enabled, an_cfg_json) = build_analytics_cfg(program);
    let smooth_scroll_js = if meta_bool(program, "smooth") { "true" } else { "false" };
    let cursor_js = if meta_bool(program, "cursor") { "true" } else { "false" };

    let mut cg = Codegen::new(program, lang.to_string());
    let bg = cg.theme_get("bg", "#07090F");
    let fg = cg.theme_get("fg", "#F4F7FC");
    let font = cg.theme_get("font", "system-ui, sans-serif");

    let mut html_bytes = 0usize;
    let mut js_bytes = 0usize;
    let mut sitemap_urls: Vec<String> = Vec::new();
    let mut rendered_pages: Vec<(String, String, String, String, String, String, String)> = Vec::new();

    for page in &program.pages {
        cg.states.clear();
        cg.state_names.clear();
        cg.for_sources.clear();
        cg.handlers.clear();
        cg.submit_handlers.clear();
        cg.close_handlers.clear();
        cg.for_alias = None;
        cg.bindings.clear();
        cg.motions.clear();
        cg.heading_count = 0;
        let (html_rel, js_rel, rel_prefix) = route_to_paths(&page.route);
        cg.rel_prefix = rel_prefix.clone();

        let mut persist_keys: Vec<String> = Vec::new();
        for st in &page.states {
            cg.state_names.insert(st.name.clone());
            if st.persist { persist_keys.push(st.name.clone()); }
        }
        for f in &page.fetches {
            cg.state_names.insert(f.name.clone());
            cg.state_names.insert(format!("{}_loading", f.name));
            cg.state_names.insert(format!("{}_error", f.name));
            cg.state_names.insert(format!("{}_status", f.name));
            cg.state_names.insert(format!("{}_ms", f.name));
        }
        for a in &page.apis {
            cg.state_names.insert(format!("{}_loading", a.name));
            cg.state_names.insert(format!("{}_error", a.name));
            cg.state_names.insert(format!("{}_status", a.name));
            cg.state_names.insert(format!("{}_ok", a.name));
            cg.state_names.insert(format!("{}_data", a.name));
            cg.state_names.insert(format!("{}_ms", a.name));
        }
        let mut form_prefixes = Vec::new();
        collect_form_prefixes(&page.nodes, &mut form_prefixes);
        for fp in &form_prefixes {
            cg.state_names.insert(format!("{fp}_loading"));
            cg.state_names.insert(format!("{fp}_error"));
            cg.state_names.insert(format!("{fp}_ok"));
            cg.state_names.insert(format!("{fp}_status"));
            cg.state_names.insert(format!("{fp}_ms"));
        }
        for st in &page.states {
            let init = cg.expr_to_js(&st.init, false);
            cg.states.push((st.name.clone(), init));
        }
        for f in &page.fetches {
            cg.states.push((f.name.clone(), "[]".into()));
            cg.states.push((format!("{}_loading", f.name), "true".into()));
            cg.states.push((format!("{}_error", f.name), "\"\"".into()));
            cg.states.push((format!("{}_status", f.name), "0".into()));
            cg.states.push((format!("{}_ms", f.name), "0".into()));
        }
        for a in &page.apis {
            cg.states.push((format!("{}_loading", a.name), "false".into()));
            cg.states.push((format!("{}_error", a.name), "\"\"".into()));
            cg.states.push((format!("{}_status", a.name), "0".into()));
            cg.states.push((format!("{}_ok", a.name), "false".into()));
            cg.states.push((format!("{}_data", a.name), "\"\"".into()));
            cg.states.push((format!("{}_ms", a.name), "0".into()));
        }
        for fp in &form_prefixes {
            cg.states.push((format!("{fp}_loading"), "false".into()));
            cg.states.push((format!("{fp}_error"), "\"\"".into()));
            cg.states.push((format!("{fp}_ok"), "false".into()));
            cg.states.push((format!("{fp}_status"), "0".into()));
            cg.states.push((format!("{fp}_ms"), "0".into()));
        }

        let persist_js = persist_keys
            .iter()
            .map(|k| format!("\"{}\"", json_escape(k)))
            .collect::<Vec<_>>()
            .join(",");
        let fetches_cfg_js = page
            .fetches
            .iter()
            .map(|f| {
                let lim = f.limit.unwrap_or(0);
                let resolved = cg.resolve_asset(&f.url);
                let tmo = f.timeout_ms.unwrap_or(10000);
                format!(
                    "\"{}\":{{\"url\":\"{}\",\"limit\":{lim},\"method\":\"{}\",\"headers\":{},\"query\":{},\"timeout\":{tmo},\"cache\":{}}}",
                    json_escape(&f.name),
                    json_escape(&resolved),
                    json_escape(&f.method),
                    props_to_json_obj(&f.headers),
                    props_to_json_obj(&f.query),
                    f.cache
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let apis_cfg_js = page
            .apis
            .iter()
            .map(|a| {
                let resolved = cg.resolve_asset(&a.url);
                let tmo = a.timeout_ms.unwrap_or(10000);
                format!(
                    "\"{}\":{{\"url\":\"{}\",\"method\":\"{}\",\"headers\":{},\"timeout\":{tmo},\"retries\":{}}}",
                    json_escape(&a.name),
                    json_escape(&resolved),
                    json_escape(&a.method),
                    props_to_json_obj(&a.headers),
                    a.retries
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let fetch_js = page
            .fetches
            .iter()
            .map(|f| format!("  reloadFetch(\"{}\");", json_escape(&f.name)))
            .collect::<Vec<_>>()
            .join("\n");

        let body_html: String = page.nodes.iter().map(|n| cg.render_node(n)).collect::<Vec<_>>().join("\n");
        let for_sources_js = cg
            .for_sources
            .iter()
            .map(|s| format!("\"{}\"", json_escape(s)))
            .collect::<Vec<_>>()
            .join(",");
        let state_init = cg.states.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(",");
        let bindings_js = cg
            .bindings
            .iter()
            .map(|b| match b.attr {
                "text" => format!("  setText(\"{}\", {});", b.id, b.expr),
                "bg" => format!("  setBg(\"{}\", {});", b.id, b.expr),
                "color" => format!("  setColor(\"{}\", {});", b.id, b.expr),
                "glow" => format!("  setBg(\"{}\", {});", b.id, b.expr),
                "show" => format!("  setShow(\"{}\", {});", b.id, b.expr),
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\n");
        let motions_js = cg
            .motions
            .iter()
            .map(|m| {
                let kf = m
                    .frames
                    .iter()
                    .map(|f| {
                        let ps = f.props.iter().map(|(k, v)| format!("\"{}\":{v}", json_escape(k))).collect::<Vec<_>>().join(",");
                        format!("{{\"t\":{},\"p\":{{{ps}}}}}", f.pct)
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let ss = m.scroll_section.as_deref().map(|s| format!("\"{}\"", json_escape(s))).unwrap_or_else(|| "null".into());
                format!(
                    "{{\"name\":\"{}\",\"target\":\"{}\",\"trigger\":\"{}\",\"scrollSection\":{ss},\"duration\":{},\"loop\":{},\"pingpong\":{},\"frames\":[{kf}]}}",
                    json_escape(&m.name), json_escape(&m.target), json_escape(&m.trigger), m.duration, m.loop_anim, m.pingpong
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let close_js = cg
            .close_handlers
            .iter()
            .map(|(id, body)| format!("  onModalClose(\"{id}\", () => {{ {body} update(); }});"))
            .collect::<Vec<_>>()
            .join("\n");
        let handlers_js = cg.handlers.iter().map(|(id, body)| format!("  on(\"{id}\", () => {{ {body} update(); }});")).collect::<Vec<_>>().join("\n");
        let submit_js = cg
            .submit_handlers
            .iter()
            .map(|fs| {
                let act_esc = json_escape(&fs.action);
                let meth_esc = json_escape(&fs.method);
                let fmt_esc = json_escape(&fs.format);
                let pfx = fs.state_prefix.as_deref().map(json_escape).unwrap_or_default();
                let trk = fs.track_name.as_deref().map(json_escape).unwrap_or_default();
                format!(
                    "  onSubmit(\"{}\", {{\"action\":\"{act_esc}\",\"method\":\"{meth_esc}\",\"format\":\"{fmt_esc}\",\"headers\":{},\"reset\":{},\"state\":\"{pfx}\",\"track\":\"{trk}\"}}, () => {{ {} update(); }}, () => {{ {} update(); }}, () => {{ {} update(); }});",
                    fs.id, fs.headers_json, fs.reset, fs.body_js, fs.success_js, fs.error_js
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let boot_js = format!(
            "window.__MAXEL_BOOT__({{\n  state:{{{state_init}}},\n  persist:[{persist_js}],\n  forSources:[{for_sources_js}],\n  fetches:{{{fetches_cfg_js}}},\n  apis:{{{apis_cfg_js}}},\n  smooth:{smooth_scroll_js},\n  cursor:{cursor_js},\n  motions:[{motions_js}],\n  analytics:{an_cfg_json},\n  bindings:({{setText,setBg,setColor,setShow}},S,SIG)=>{{ {bindings_js} }},\n  handlers:({{on,apiHelper,reloadFetch}},S,SIG,update,track)=>{{ {handlers_js} }},\n  submits:({{onSubmit}},S,SIG,update)=>{{ {submit_js} }},\n  closes:({{onModalClose}},S,SIG,update)=>{{ {close_js} }},\n  fetchesInit:({{reloadFetch}},S,SIG,update)=>{{ {fetch_js} }}\n}});\n"
        );
        let js = if program.pages.len() > 1 {
            boot_js
        } else {
            format!("{UI_RUNTIME_JS}\n{boot_js}")
        };

        let page_title = page.props.iter().find(|p| p.name == "title").and_then(|p| if let Expr::Str(s) = &p.value { Some(s.clone()) } else { None }).unwrap_or_else(|| title.to_string());
        let page_desc = page.props.iter().find(|p| p.name == "description").and_then(|p| if let Expr::Str(s) = &p.value { Some(s.clone()) } else { None }).unwrap_or_else(|| desc.to_string());
        rendered_pages.push((page.route.clone(), html_rel, js_rel, rel_prefix, body_html, page_title, page_desc));
        let js_out = rendered_pages.last().unwrap().2.clone();
        js_bytes += js.len();
        files.push((js_out, js));

        if let Some(b) = base_url
            && page.route != "/404" && page.route != "/404.html" {
                let loc = if page.route == "/" || page.route.is_empty() {
                    format!("{b}/")
                } else {
                    format!("{b}/{}/", page.route.trim_matches('/'))
                };
                sitemap_urls.push(loc);
            }
    }

    let is_multipage = program.pages.len() > 1;
    if is_multipage {
        js_bytes += UI_RUNTIME_JS.len();
        files.push(("maxel-runtime.js".into(), UI_RUNTIME_JS.to_string()));
    }
    let has_stage = !cg.stages.is_empty();
    let has_mini3d = cg.mini3d_count > 0;
    let has_shader = !cg.shaders.is_empty();
    let analytics_head = build_analytics_adapters(program);
    for (route, html_rel, js_rel, rel_prefix, body_html, ptitle, pdesc) in &rendered_pages {
        let head_extra = build_head_extra(program, ptitle, pdesc, route);
        let (use_head, use_body, use_init_js) = build_use_tags(program, rel_prefix);
        let init_script_tag = if !use_init_js.is_empty() {
            format!("\n  <script>(function mxInit(n){{ {use_init_js} if (n < 20 && ((document.querySelector('[data-sc-chart]') && !window.Chart) || (document.querySelector('[data-lucide]') && !window.lucide))) setTimeout(function(){{ mxInit(n + 1); }}, 120); }})(0);window.addEventListener('DOMContentLoaded',function(){{ let n=0; (function tick(){{ {use_init_js} n++; if (n < 20 && ((document.querySelector('[data-sc-chart]') && !window.Chart) || (document.querySelector('[data-lucide]') && !window.lucide))) setTimeout(tick, 120); }})(); }});</script>")
        } else {
            String::new()
        };
        let stage_script_tag = if has_stage {
            format!("\n  <script src=\"{rel_prefix}stage.js\" defer></script>")
        } else {
            String::new()
        };
        let mini_script_tag = if has_mini3d {
            format!("\n  <script src=\"{rel_prefix}mini3d.js\" defer></script>")
        } else {
            String::new()
        };
        let shader_script_tag = if has_shader {
            format!("\n  <script src=\"{rel_prefix}shader.js\" defer></script>")
        } else {
            String::new()
        };
        let js_file_name = Path::new(js_rel).file_name().and_then(|s| s.to_str()).unwrap_or("app.js");
        let runtime_script_tag = if is_multipage {
            format!("\n  <script src=\"{rel_prefix}maxel-runtime.js\" defer></script>")
        } else {
            String::new()
        };
    let default_theme_mode = if cg.is_light() { "light" } else { "dark" };
    let theme_boot_js = if body_html_has_toggle(&rendered_pages) {
        format!("\n  <script>(function(){{try{{var t=localStorage.getItem('maxel:site:theme')||'{default_theme_mode}';document.documentElement.setAttribute('data-maxel-theme',t);}}catch(_){{}}}})();</script>")
    } else {
        String::new()
    };
  let html = format!(
            "<!doctype html>\n<html lang=\"{}\" data-sc-default-theme=\"{default_theme_mode}\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n  <title>{}</title>\n  <meta name=\"description\" content=\"{}\">{head_extra}{use_head}{analytics_head}{theme_boot_js}\n  <link rel=\"stylesheet\" href=\"{rel_prefix}app.css\">\n  <script>document.documentElement.classList.add('sc-js');setTimeout(function(){{if(!window.__MAXEL__)document.documentElement.classList.remove('sc-js');}},1500);</script>\n</head>\n<body>\n  <main class=\"sc-root\">\n{body_html}\n  </main>{use_body}\n  {runtime_script_tag}\n  <script src=\"{js_file_name}\" defer></script>{stage_script_tag}{mini_script_tag}{shader_script_tag}{init_script_tag}\n</body>\n</html>\n",
            html_escape(lang),
            html_escape(ptitle),
            html_escape(pdesc)
        );
        html_bytes += html.len();
        files.push((html_rel.clone(), html));
    }

    if !sitemap_urls.is_empty() {
        let entries: String = sitemap_urls
            .iter()
            .map(|u| format!("  <url><loc>{}</loc></url>\n", html_escape(u)))
            .collect();
        let sm = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{entries}</urlset>\n"
        );
        files.push(("sitemap.xml".into(), sm));
    }

    let body_extra = if cg.has_fullscreen_stage { "overflow:hidden;height:100vh;" } else { "" };
    let stage_css = if has_stage {
        ".sc-canvas{position:relative;z-index:2;width:100%;height:100%;display:block;cursor:grab;touch-action:none}.sc-canvas:active{cursor:grabbing}.sc-stage-glow{position:absolute;inset:12%;border-radius:999px;filter:blur(72px);opacity:.34;z-index:1;transition:background-color .55s ease;pointer-events:none}.sc-stage-hint{position:absolute;bottom:14px;right:18px;z-index:3;font-size:11px;letter-spacing:.08em;text-transform:uppercase;color:rgba(244,247,252,.42);pointer-events:none}.sc-hud{position:fixed;top:24px;right:28px;z-index:25;display:flex;align-items:center;gap:8px;padding:7px 13px;border-radius:999px;background:rgba(10,14,22,.56);border:1px solid rgba(255,255,255,.12);backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);font-size:11px;font-weight:700;letter-spacing:.08em;color:#d6e0f0;pointer-events:none}.sc-hud-dot{width:7px;height:7px;border-radius:99px;background:var(--sc-accent,#38BDF8);box-shadow:0 0 12px var(--sc-accent,#38BDF8)}.sc-parts{position:fixed;top:64px;right:28px;z-index:25;width:272px;max-height:calc(100vh - 180px);overflow:auto;display:flex;flex-direction:column;gap:6px;padding:10px;border-radius:14px;background:rgba(10,14,22,.64);border:1px solid rgba(255,255,255,.12);backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);font-size:12px;color:#dce4f2;pointer-events:auto}.sc-parts[hidden]{display:none}.sc-parts-hd{display:flex;justify-content:space-between;align-items:center;font-size:10px;font-weight:700;letter-spacing:.09em;text-transform:uppercase;color:#93A0B8;padding:0 2px 4px}.sc-part-row{display:flex;align-items:center;justify-content:space-between;gap:6px;padding:6px 8px;border-radius:9px;background:rgba(255,255,255,.04);border:1px solid rgba(255,255,255,.07)}.sc-part-name{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:600;max-width:110px}.sc-part-badges{display:flex;gap:3px;align-items:center}.sc-tb{font-size:9px;padding:1px 4px;border-radius:4px;background:color-mix(in srgb,var(--sc-accent,#38BDF8) 18%,transparent);color:var(--sc-accent,#38BDF8);font-weight:700}.sc-pbtn{border:1px solid rgba(255,255,255,.14);background:rgba(255,255,255,.06);color:#e2e8f0;border-radius:6px;padding:2px 6px;font-size:10px;font-weight:700;cursor:pointer}.sc-pbtn.on{background:var(--sc-accent,#38BDF8);color:#fff;border-color:var(--sc-accent,#38BDF8)}.sc-drop{position:fixed;inset:18px;z-index:50;display:none;place-items:center;border:2px dashed var(--sc-accent,#38BDF8);border-radius:24px;background:rgba(7,12,20,.78);backdrop-filter:blur(14px);font-size:20px;font-weight:700;color:var(--sc-accent,#38BDF8);pointer-events:none}.sc-drop.active{display:grid}.sc-swatches{display:inline-flex;align-items:center;gap:7px;padding:0 6px}.sc-swatch{width:24px;height:24px;border-radius:999px;border:2px solid rgba(255,255,255,.22);cursor:pointer;transition:transform .25s cubic-bezier(.2,1.4,.3,1),box-shadow .25s ease;padding:0}.sc-swatch:hover{transform:scale(1.16)}.sc-swatch.active{border-color:#fff;transform:scale(1.14);box-shadow:0 0 0 3px rgba(255,255,255,.16)}.sc-file-btn{display:inline-flex;align-items:center;padding:9px 14px;border-radius:12px;background:color-mix(in srgb,var(--sc-accent,#38BDF8) 14%,transparent);border:1px solid color-mix(in srgb,var(--sc-accent,#38BDF8) 38%,transparent);color:var(--sc-accent,#38BDF8);font-size:13.5px;font-weight:700;cursor:pointer;transition:transform .25s cubic-bezier(.2,1.4,.3,1),background .2s ease;white-space:nowrap}.sc-file-btn:hover{transform:scale(1.04);background:color-mix(in srgb,var(--sc-accent,#38BDF8) 22%,transparent)}"
    } else {
        ""
    };

    let theme_accent = cg.theme_get("accent", if cg.is_light() { "#2563EB" } else { "#60A5FA" });
    let acc_body_col = if cg.is_light() { "#475569" } else { "#a8b4cb" };
    let body_bg_css = if cg.is_light() {
        format!("background:{bg};")
    } else {
        format!("background:radial-gradient(ellipse 80% 55% at 50% -10%,color-mix(in srgb, {theme_accent} 16%, transparent),transparent 65%),{bg};")
    };
    let theme_switch_css = "html[data-maxel-theme=dark],html[data-maxel-theme=dark] body{background:#0B1120!important;color:#F1F5F9!important}html[data-maxel-theme=dark] header,html[data-maxel-theme=dark] footer{background:rgba(15,23,42,.92)!important;border-color:rgba(148,163,184,.22)!important;color:#F1F5F9!important}html[data-maxel-theme=dark] header p,html[data-maxel-theme=dark] header a:not(.sc-link-btn),html[data-maxel-theme=dark] footer p,html[data-maxel-theme=dark] footer a:not(.sc-link-btn){color:#F1F5F9!important}html[data-maxel-theme=dark] article,html[data-maxel-theme=dark] .sc-prose,html[data-maxel-theme=dark] .sc-prose p,html[data-maxel-theme=dark] .sc-prose li,html[data-maxel-theme=dark] .sc-prose h1,html[data-maxel-theme=dark] .sc-prose h2,html[data-maxel-theme=dark] .sc-prose h3,html[data-maxel-theme=dark] .sc-prose h4{color:#E2E8F0!important}html[data-maxel-theme=dark] article:not(.sc-prose){background:#111A2E!important;border-color:rgba(148,163,184,.22)!important}html[data-maxel-theme=dark] article:not(.sc-prose) h1,html[data-maxel-theme=dark] article:not(.sc-prose) h2,html[data-maxel-theme=dark] article:not(.sc-prose) h3,html[data-maxel-theme=dark] article:not(.sc-prose) h4,html[data-maxel-theme=dark] article:not(.sc-prose) h5,html[data-maxel-theme=dark] article:not(.sc-prose) h6{color:#F1F5F9!important}html[data-maxel-theme=dark] article:not(.sc-prose) p{color:#CBD5E1!important}html[data-maxel-theme=dark] hr{border-color:rgba(148,163,184,.22)!important;background:rgba(148,163,184,.22)!important}html[data-maxel-theme=dark] .sc-prose code{background:rgba(148,163,184,.18)!important;color:#E2E8F0!important}html[data-maxel-theme=dark] .sc-prose blockquote{background:rgba(30,41,59,.7)!important;color:#CBD5E1!important}html[data-maxel-theme=dark] .sc-theme-toggle{background:rgba(255,255,255,.1)!important;border-color:rgba(255,255,255,.22)!important;color:#F8FAFC!important}html[data-maxel-theme=light],html[data-maxel-theme=light] body{background:#FFFFFF!important;color:#0F172A!important}html[data-maxel-theme=light] header,html[data-maxel-theme=light] footer{background:rgba(255,255,255,.94)!important;border-color:#E2E8F0!important;color:#0F172A!important}.sc-for-empty{grid-column:1/-1;padding:28px 20px;text-align:center;border:1px dashed rgba(100,116,139,.4);border-radius:14px;color:#64748B;font-size:14.5px}.sc-for-skel{height:110px;border-radius:14px;background:linear-gradient(90deg,rgba(148,163,184,.14),rgba(148,163,184,.28),rgba(148,163,184,.14));background-size:200% 100%;animation:scSkel 1.2s ease-in-out infinite}@keyframes scSkel{from{background-position:200% 0}to{background-position:-200% 0}}";
    let ui3d_css = format!(
        "[hidden]{{display:none!important}}.sc-if{{display:contents}}{theme_switch_css}.sc-cue-line{{width:1.5px;height:36px;background:linear-gradient(to bottom,currentColor,transparent);animation:scCue 1.8s ease-in-out infinite}}@keyframes scCue{{0%,100%{{transform:scaleY(.65);opacity:.45}}50%{{transform:scaleY(1);opacity:1}}}}header a.is-active,nav a.is-active{{opacity:1!important;background:rgba(255,255,255,.16);border-radius:999px}}.sc-cursor{{position:fixed;top:0;left:0;width:28px;height:28px;border-radius:999px;border:1.5px solid rgba(255,255,255,.72);mix-blend-mode:difference;pointer-events:none;z-index:9999;will-change:transform;transition:border-color .18s}}[data-sc-reveal-at]{{opacity:0;transform:translateY(22px) scale(.97);transition:opacity .48s ease,transform .56s cubic-bezier(.22,1,.36,1)}}[data-sc-reveal-at].sc-pin-on{{opacity:1;transform:none}}[data-sc-reveal]{{transition:clip-path .8s cubic-bezier(.22,1,.36,1),opacity .65s ease}}html.sc-js [data-sc-reveal=clip-up]:not(.sc-revealed){{clip-path:inset(100% 0 0 0);opacity:0}}[data-sc-reveal=clip-up].sc-revealed{{clip-path:inset(0 0 0 0);opacity:1}}html.sc-js [data-sc-reveal=clip-circle]:not(.sc-revealed){{clip-path:circle(0% at 50% 50%);opacity:0}}[data-sc-reveal=clip-circle].sc-revealed{{clip-path:circle(150% at 50% 50%);opacity:1}}html.sc-js [data-sc-reveal=fade]:not(.sc-revealed){{opacity:0}}[data-sc-reveal=fade].sc-revealed{{opacity:1}}.sc-overlay>*{{pointer-events:auto}}.sc-exp-btn{{position:absolute;top:12px;right:12px;z-index:20;width:32px;height:32px;border-radius:10px;border:1px solid rgba(255,255,255,.22);background:rgba(7,12,22,.74);color:#e6edf7;font-size:15px;font-weight:700;display:grid;place-items:center;cursor:pointer;opacity:0;transform:scale(.88);transition:opacity .2s ease,transform .22s cubic-bezier(.2,1.3,.3,1),background .2s ease;backdrop-filter:blur(10px)}}.sc-exp-btn:hover{{background:var(--sc-accent,#2563EB);color:#fff;border-color:var(--sc-accent,#2563EB)}}.sc-expand-ov{{position:fixed;inset:0;z-index:999;display:grid;place-items:center;padding:4vh 4vw;background:rgba(3,5,10,.76);backdrop-filter:blur(22px);-webkit-backdrop-filter:blur(22px);opacity:0;transition:opacity .24s ease}}.sc-expand-ov.open{{opacity:1}}.sc-expanded-card{{width:min(1080px,92vw)!important;max-height:90vh;overflow:auto;position:relative!important;transform:perspective(1400px) rotateX(calc(var(--lrx,0deg) * var(--sc-depth,1))) rotateY(calc(var(--lry,0deg) * var(--sc-depth,1))) scale(1)!important;box-shadow:0 40px 120px rgba(0,0,0,.8),0 0 60px color-mix(in srgb, var(--sc-accent,#2563EB) 24%, transparent)!important;animation:scExpIn .32s cubic-bezier(.18,1.28,.3,1) both}}.sc-expanded-card>figure{{max-height:52vh!important;aspect-ratio:16/9!important}}.sc-expanded-card>h3{{font-size:clamp(28px,4vw,42px)!important}}.sc-expanded-card>p{{font-size:clamp(16px,1.8vw,20px)!important}}.sc-exp-close{{position:absolute;top:16px;right:16px;z-index:30;width:40px;height:40px;border-radius:12px;border:1px solid rgba(255,255,255,.22);background:rgba(7,12,22,.82);color:#fff;font-size:24px;line-height:1;display:grid;place-items:center;cursor:pointer}}.sc-exp-close:hover{{background:var(--sc-accent,#2563EB);color:#fff}}@keyframes scExpIn{{from{{opacity:0;transform:scale(.76) translateY(30px)}}to{{opacity:1;transform:none}}}}.sc-li-ico{{width:18px;height:18px;flex:0 0 18px;margin-top:2px}}.sc-li-dot{{width:7px;height:7px;border-radius:999px;flex:0 0 7px;margin-top:7px}}.sc-acc summary{{list-style:none;cursor:pointer;padding:16px 20px;font-weight:700;font-size:15.5px;display:flex;align-items:center;justify-content:space-between;gap:12px;user-select:none}}.sc-acc summary::-webkit-details-marker{{display:none}}.sc-acc summary::after{{content:'+';font-size:20px;font-weight:400;opacity:.7;transition:transform .2s ease}}.sc-acc[open] summary::after{{content:'−'}}.sc-acc-body{{padding:0 20px 18px;color:{acc_body_col};font-size:14.5px;line-height:1.58}}.sc-acc-p{{margin:0}}.sc-in-label{{font-size:11px;font-weight:700;letter-spacing:.09em;text-transform:uppercase;color:#64748B;transform:translateZ(calc(6px * var(--sc-depth,1)))}}.sc-root{{display:flex;flex-direction:column}}\
[data-sc-enter]{{opacity:0;will-change:transform,opacity}}[data-sc-enter].sc-in{{opacity:1;animation-duration:.82s;animation-timing-function:cubic-bezier(.22,1.18,.32,1);animation-fill-mode:both;animation-delay:var(--sc-delay,0ms)}}\
[data-sc-enter].sc-entered{{opacity:1}}\
[data-sc-enter=slide-up].sc-in:not(.sc-entered){{animation-name:scSlideUp}}[data-sc-enter=slide-left].sc-in:not(.sc-entered){{animation-name:scSlideLeft}}[data-sc-enter=slide-right].sc-in:not(.sc-entered){{animation-name:scSlideRight}}\
[data-sc-enter=fly-in].sc-in:not(.sc-entered){{animation-name:scFlyIn}}[data-sc-enter=zoom-in].sc-in:not(.sc-entered){{animation-name:scZoomIn}}[data-sc-enter=flip-in].sc-in:not(.sc-entered){{animation-name:scFlipIn}}\
[data-sc-enter=arc-in].sc-in:not(.sc-entered){{animation-name:scArcIn}}[data-sc-enter=twist-arc].sc-in:not(.sc-entered){{animation-name:scTwistArc}}\
[data-sc-anim=float]:not([data-sc-enter]),[data-sc-anim=float].sc-entered{{animation:scFloat 4.2s ease-in-out infinite}}\
[data-sc-anim=pulse]:not([data-sc-enter]),[data-sc-anim=pulse].sc-entered{{animation:scPulse 2.8s ease-in-out infinite}}\
[data-sc-anim=stretch][data-sc-axis=x]:not([data-sc-enter]),[data-sc-anim=stretch][data-sc-axis=x].sc-entered{{animation:scStretchX 3.4s ease-in-out infinite}}\
[data-sc-anim=stretch][data-sc-axis=y]:not([data-sc-enter]),[data-sc-anim=stretch][data-sc-axis=y].sc-entered{{animation:scStretchY 3.4s ease-in-out infinite}}\
[data-sc-anim=squeeze][data-sc-axis=x]:not([data-sc-enter]),[data-sc-anim=squeeze][data-sc-axis=x].sc-entered{{animation:scSqueezeX 3.4s ease-in-out infinite}}\
[data-sc-anim=squeeze][data-sc-axis=y]:not([data-sc-enter]),[data-sc-anim=squeeze][data-sc-axis=y].sc-entered{{animation:scSqueezeY 3.4s ease-in-out infinite}}\
[data-sc-anim=orbit-arc]:not([data-sc-enter]),[data-sc-anim=orbit-arc].sc-entered{{animation:scOrbitArc 5.6s ease-in-out infinite}}\
@keyframes scSlideUp{{from{{opacity:0;transform:translate3d(0,48px,0)}}to{{opacity:1;transform:none}}}}\
@keyframes scSlideLeft{{from{{opacity:0;transform:translate3d(68px,0,0)}}to{{opacity:1;transform:none}}}}\
@keyframes scSlideRight{{from{{opacity:0;transform:translate3d(-68px,0,0)}}to{{opacity:1;transform:none}}}}\
@keyframes scFlyIn{{from{{opacity:0;transform:perspective(1000px) translate3d(0,60px,-220px) scale(.82)}}to{{opacity:1;transform:none}}}}\
@keyframes scZoomIn{{from{{opacity:0;transform:scale(.76)}}to{{opacity:1;transform:none}}}}\
@keyframes scFlipIn{{from{{opacity:0;transform:perspective(900px) rotateX(-68deg) translateY(28px)}}to{{opacity:1;transform:none}}}}\
@keyframes scArcIn{{0%{{opacity:0;transform:perspective(1000px) translate3d(-120px,90px,-140px) rotateZ(-14deg) scale(.86)}}55%{{opacity:1;transform:perspective(1000px) translate3d(24px,-26px,30px) rotateZ(4deg) scale(1.03)}}100%{{opacity:1;transform:none}}}}\
@keyframes scTwistArc{{0%{{opacity:0;transform:perspective(1100px) translate3d(130px,110px,-180px) rotateY(-42deg) rotateZ(18deg) scale(.78)}}55%{{opacity:1;transform:perspective(1100px) translate3d(-18px,-30px,42px) rotateY(10deg) rotateZ(-4deg) scale(1.04)}}100%{{opacity:1;transform:none}}}}\
@keyframes scFloat{{0%,100%{{translate:0 0}}50%{{translate:0 -12px}}}}\
@keyframes scPulse{{0%,100%{{scale:1}}50%{{scale:1.04}}}}\
@keyframes scStretchX{{0%,100%{{scale:1 1}}50%{{scale:1.07 .95}}}}\
@keyframes scStretchY{{0%,100%{{scale:1 1}}50%{{scale:.96 1.08}}}}\
@keyframes scSqueezeX{{0%,100%{{scale:1 1}}50%{{scale:.92 1.06}}}}\
@keyframes scSqueezeY{{0%,100%{{scale:1 1}}50%{{scale:1.05 .92}}}}\
@keyframes scOrbitArc{{0%{{translate:0 0;rotate:0deg}}25%{{translate:16px -14px;rotate:2deg}}50%{{translate:0 -22px;rotate:0deg}}75%{{translate:-16px -14px;rotate:-2deg}}100%{{translate:0 0;rotate:0deg}}}}"
    );
    let is_auto_preset = program.theme.iter().any(|p| p.name == "preset" && matches!(&p.value, Expr::Str(s) | Expr::Ident(s) if s == "auto"));
    let auto_theme_css = if is_auto_preset {
        "@media(prefers-color-scheme:dark){:root:not([data-maxel-theme=light]){--sc-bg:#0B1120;--sc-surface:#111A2E;--sc-border:rgba(148,163,184,.22);--sc-fg:#F1F5F9;--sc-muted:#94A3B8}html:not([data-maxel-theme=light]),html:not([data-maxel-theme=light]) body{background:#0B1120;color:#F1F5F9}html:not([data-maxel-theme=light]) article:not(.sc-prose){background:#111A2E;border-color:rgba(148,163,184,.22);color:#F1F5F9}html:not([data-maxel-theme=light]) table th{color:#94A3B8;border-color:rgba(148,163,184,.22)}html:not([data-maxel-theme=light]) table td{color:#F1F5F9;border-color:rgba(148,163,184,.14)}}"
    } else {
        ""
    };
    let mobile_polish_css = ":focus-visible{outline:2px solid var(--sc-accent,#2563EB);outline-offset:2px}@media(max-width:720px){section{padding-inline:clamp(16px,5vw,28px)!important}header.sc-hdr-float{max-width:94vw!important;padding:6px 10px!important;gap:8px!important;flex-wrap:nowrap!important;justify-content:flex-start!important}header.sc-hdr-float nav{gap:4px!important;flex-wrap:nowrap!important}[data-sc-pin=\"1\"]{min-height:auto!important}[data-sc-pin=\"1\"]>div{position:relative!important;height:auto!important;overflow:visible!important}[data-sc-horiz=\"1\"]{flex-wrap:wrap!important;width:100%!important;transform:none!important}table th,table td{padding:11px 12px!important;font-size:14px!important}}@media(max-width:520px){header.sc-hdr-float .sc-chapter{display:none!important}}";
    let theme_surface = cg.theme_get("surface", if cg.is_light() { "#F8FAFC" } else { "rgba(14,20,34,.82)" });
    let theme_border = cg.theme_get("border", if cg.is_light() { "#E2E8F0" } else { "rgba(255,255,255,.12)" });
    let css = format!(
        "*,*::before,*::after{{box-sizing:border-box}}:root{{--sc-depth:1;--sc-bg:{bg};--sc-surface:{theme_surface};--sc-border:{theme_border};--sc-fg:{fg};--sc-accent:{theme_accent}}}html{{scroll-behavior:smooth;background:{bg};color:{fg};font-family:{font}}}body{{margin:0;min-height:100vh;{body_extra}{body_bg_css}-webkit-font-smoothing:antialiased}}{ui3d_css}{stage_css}{auto_theme_css}{mobile_polish_css}\n{}\n@media(prefers-reduced-motion:reduce){{*,*::before,*::after{{animation-duration:.01ms!important;transition-duration:.01ms!important}}}}\n",
        cg.css_rules.join("\n")
    );
    files.push(("app.css".into(), css.clone()));

    // Framework-agnostic Web Components (<maxel-app> & <maxel-product>) for Shopify/WooCommerce/Tilda/React/Vue/HTML
    let bg_esc = json_escape(&bg);
    let embed_js = format!(
        r##"(() => {{
  const safeEmbedUrl = (u) => {{
    const s = String(u || "").trim();
    const low = s.replace(/[\s\x00-\x1f]/g, "").toLowerCase();
    if (low.startsWith("javascript:") || low.startsWith("vbscript:") || low.startsWith("data:text/html") || low.startsWith("data:image/svg")) return "#";
    return s || "#";
  }};
  class MaxelApp extends HTMLElement {{
    connectedCallback() {{
      if (this.dataset.mounted) return; this.dataset.mounted = "1";
      const base = safeEmbedUrl(this.getAttribute("src") || "./");
      const h = (this.getAttribute("height") || "640px").replace(/[^0-9a-zA-Z%.]/g, "") || "640px";
      const r = (this.getAttribute("radius") || "18px").replace(/[^0-9a-zA-Z%.]/g, "") || "18px";
      const iframe = document.createElement("iframe");
      iframe.src = base === "#" ? "about:blank" : (base.endsWith(".html") ? base : base.replace(/\/?$/, "/") + "index.html");
      iframe.style.cssText = "width:100%;height:" + h + ";border:0;border-radius:" + r + ";display:block;background:{bg_esc}";
      iframe.setAttribute("loading", "lazy");
      iframe.setAttribute("allow", "fullscreen");
      this.appendChild(iframe);
    }}
  }}
  class MaxelProduct extends HTMLElement {{
    connectedCallback() {{
      if (this.dataset.mounted) return; this.dataset.mounted = "1";
      const title = this.getAttribute("title") || "Product";
      const price = this.getAttribute("price") || "";
      const currency = this.getAttribute("currency") || "";
      const accent = this.getAttribute("accent") || "var(--sc-accent,#2563EB)";
      const src = this.getAttribute("src") || "";
      const href = this.getAttribute("href") || "#";
      const wrap = document.createElement("article");
      wrap.style.cssText = `font-family:Inter,system-ui,sans-serif;border-radius:20px;padding:18px;background:var(--sc-surface,#FFFFFF);border:1px solid var(--sc-border,rgba(15,23,42,.12));color:var(--sc-fg,#0F172A);display:flex;flex-direction:column;gap:12px;transition:transform .28s cubic-bezier(.2,1.25,.32,1),box-shadow .28s ease;max-width:340px`;
      wrap.onpointermove = (e) => {{
        const r = wrap.getBoundingClientRect();
        const nx = ((e.clientX - r.left) / Math.max(1, r.width)) * 2 - 1;
        const ny = ((e.clientY - r.top) / Math.max(1, r.height)) * 2 - 1;
        wrap.style.transform = `perspective(900px) rotateX(${{-ny*8}}deg) rotateY(${{nx*8}}deg) translateZ(16px) scale(1.02)`;
        wrap.style.boxShadow = `0 20px 44px rgba(15,23,42,.16), 0 0 24px color-mix(in srgb, ${{accent}} 26%, transparent)`;
      }};
      wrap.onpointerleave = () => {{ wrap.style.transform = ""; wrap.style.boxShadow = ""; }};
      const safeUrl = (u) => safeEmbedUrl(u);
      wrap.textContent = "";
      if (src && safeUrl(src) !== "#") {{
        const img = document.createElement("img");
        img.src = safeUrl(src); img.alt = title;
        img.style.cssText = "width:100%;aspect-ratio:16/10;object-fit:cover;border-radius:12px;display:block";
        wrap.appendChild(img);
      }}
      const ttl = document.createElement("div");
      ttl.style.cssText = "font-size:18px;font-weight:800"; ttl.textContent = title;
      const row = document.createElement("div");
      row.style.cssText = "display:flex;align-items:center;justify-content:space-between;gap:10px";
      const pr = document.createElement("strong");
      pr.style.cssText = `color:${{accent}};font-size:17px`; pr.textContent = `${{price}} ${{currency}}`.trim();
      const cta = document.createElement("a");
      cta.href = safeUrl(href);
      cta.style.cssText = `background:${{accent}};color:#FFFFFF;text-decoration:none;font-weight:700;font-size:13px;padding:8px 14px;border-radius:10px`;
      cta.textContent = this.getAttribute("cta") || "Buy";
      row.append(pr, cta); wrap.append(ttl, row);
      this.appendChild(wrap);
    }}
  }}
  if (typeof customElements !== "undefined") {{
    if (!customElements.get("maxel-app")) customElements.define("maxel-app", MaxelApp);
    if (!customElements.get("maxel-product")) customElements.define("maxel-product", MaxelProduct);
  }}
}})();
"##
    );
    files.push(("maxel-embed.js".into(), embed_js));
    let mut stage_bytes = 0usize;
    let mut stage_js_bytes = 0usize;
    let mut mini3d_bytes = 0usize;
    let mut shader_bytes = 0usize;
    if has_mini3d {
        mini3d_bytes = MINI3D_RUNTIME_JS.len();
        stage_bytes += mini3d_bytes;
        files.push(("mini3d.js".into(), MINI3D_RUNTIME_JS.to_string()));
    }
    if has_shader {
        let shader_configs = cg
            .shaders
            .iter()
            .map(|sh| {
                format!(
                    "{{id:\"{}\",speed:{},alpha:{},color:(S,SIG)=>({}),frag:\"{}\"}}",
                    json_escape(&sh.id),
                    sh.speed,
                    sh.alpha,
                    sh.color_expr,
                    json_escape(&sh.frag)
                )
            })
            .collect::<Vec<_>>()
            .join(",\n");
        let shader_js = SHADER_RUNTIME_JS.replace("__SHADERS__", &shader_configs);
        shader_bytes = shader_js.len();
        stage_bytes += shader_bytes;
        files.push(("shader.js".into(), shader_js));
    }
    if has_stage {
        let stage_configs = cg
            .stages
            .iter()
            .map(|st| {
                let vf = st.variant_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let pf = st.paint_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let lf = st.lights_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let sf = st.spin_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let ef = st.explode_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                let mu = st.model_url.as_deref().map(|v| format!("\"{}\"", json_escape(v))).unwrap_or_else(|| "null".into());
                let parts_js = st
                    .parts
                    .iter()
                    .map(|pr| {
                        let c = pr.color_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let m = pr.metal_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let r = pr.rough_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let e = pr.emissive_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let v = pr.visible_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let fw = pr.follow.as_deref().map(|f| format!("\"{}\"", json_escape(f))).unwrap_or_else(|| "null".into());
                        format!("{{name:\"{}\",color:{c},metal:{m},rough:{r},emissive:{e},visible:{v},follow:{fw}}}", json_escape(&pr.name))
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let shapes_js = st
                    .shapes
                    .iter()
                    .map(|sh| {
                        let prof = sh.profile.iter().map(|p| format!("[{},{}]", p[0], p[1])).collect::<Vec<_>>().join(",");
                        let col = sh.color_expr.as_deref().map(|v| format!("(S,SIG)=>({v})")).unwrap_or_else(|| "null".into());
                        let fw = sh.follow.as_deref().map(|f| format!("\"{}\"", json_escape(f))).unwrap_or_else(|| "null".into());
                        let mu = sh.map_url.as_deref().map(|u| format!("\"{}\"", json_escape(u))).unwrap_or_else(|| "null".into());
                        let rmu = sh.rough_map_url.as_deref().map(|u| format!("\"{}\"", json_escape(u))).unwrap_or_else(|| "null".into());
                        let bmu = sh.bump_map_url.as_deref().map(|u| format!("\"{}\"", json_escape(u))).unwrap_or_else(|| "null".into());
                        let cmu = sh.cap_map_url.as_deref().map(|u| format!("\"{}\"", json_escape(u))).unwrap_or_else(|| "null".into());
                        format!(
                            "{{name:\"{}\",op:\"{}\",profile:[{prof}],segments:{},subdiv:{},bevel:{},size:[{},{},{}],pos:[{},{},{}],mirrorX:{},radial:{},material:\"{}\",opacity:{},color:{col},follow:{fw},mapUrl:{mu},roughMapUrl:{rmu},bumpMapUrl:{bmu},capMapUrl:{cmu},onlyHero:{},ribbonWidth:{},bumpScale:{},radius:{},coils:{},orbit:{}}}",
                            json_escape(&sh.name), json_escape(&sh.op), sh.segments, sh.subdiv, sh.bevel,
                            sh.size[0], sh.size[1], sh.size[2], sh.pos[0], sh.pos[1], sh.pos[2], sh.mirror_x, sh.radial, json_escape(&sh.material), sh.opacity, sh.only_hero, sh.ribbon_width, sh.bump_scale, sh.radius, sh.coils, sh.orbit
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    "{{id:\"{id}\",fullscreen:{fs},backdrop:{bd},alpha:{al},envMode:{em},idleFloat:{ifl},tiltAmt:{tl},instances:{ins},mesh:\"{mesh}\",modelUrl:{mu},fitAuto:{fa},fov:{fov},cam:[{cx},{cy},{cz}],camTarget:[{tx},{ty},{tz}],intensity:{li},exposure:{ex},bloom:{bl},vignette:{vg},grain:{gr},floorMode:{fm},backend:\"{bk}\",stiffness:{ks},damping:{kd},rotY:(S,SIG)=>({ry}),rotX:(S,SIG)=>({rx}),scale:(S,SIG)=>({sc}),color:(S,SIG)=>({cl}),variant:{vf},paint:{pf},lights:{lf},spinning:{sf},explode:{ef},grade:(S,SIG)=>({gd}),parts:[{parts_js}],shapes:[{shapes_js}]}}",
                    id = st.id,
                    fs = st.fullscreen,
                    bd = st.backdrop,
                    al = st.alpha,
                    em = st.env_mode,
                    ifl = st.idle_float,
                    tl = st.tilt_amt,
                    ins = st.instances,
                    mesh = json_escape(&st.mesh),
                    mu = mu,
                    fa = st.fit_auto,
                    fov = st.fov,
                    cx = st.cam_pos[0],
                    cy = st.cam_pos[1],
                    cz = st.cam_pos[2],
                    tx = st.cam_target[0],
                    ty = st.cam_target[1],
                    tz = st.cam_target[2],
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
        stage_js_bytes = stage_js.len();
        stage_bytes += stage_js_bytes;
        files.push(("stage.js".into(), stage_js));
    }

    Ok((files, BuildStats { html_bytes, css_bytes: css.len(), js_bytes, stage_bytes, stage_js_bytes, mini3d_bytes, shader_bytes, stage_count: cg.stages.len(), page_count: rendered_pages.len(), mini3d_count: cg.mini3d_count, shader_count: cg.shaders.len() }))
}

fn is_css_func(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty()
        || t.contains(';')
        || t.contains('{')
        || t.contains('}')
        || t.contains('<')
        || t.contains('>')
        || t.contains('\\')
    {
        return false;
    }
    let low = t.to_ascii_lowercase();
    if low.contains("expression(") || low.contains("javascript:") || low.contains("vbscript:") || low.contains("data:text/html") || low.contains("data:image/svg") {
        return false;
    }
    let mut depth = 0i32;
    for ch in t.chars() {
        if ch == '(' { depth += 1; }
        else if ch == ')' {
            depth -= 1;
            if depth < 0 { return false; }
        }
    }
    if depth != 0 || !t.ends_with(')') {
        return false;
    }
    low.starts_with("linear-gradient(")
        || low.starts_with("radial-gradient(")
        || low.starts_with("conic-gradient(")
        || low.starts_with("url(")
        || low.starts_with("calc(")
        || low.starts_with("clamp(")
        || low.starts_with("var(")
        || low.starts_with("color-mix(")
        || low.starts_with("rgba(")
        || low.starts_with("rgb(")
        || low.starts_with("hsl(")
        || low.starts_with("hsla(")
}

fn expr_to_static_css(expr: &Expr) -> String {
    match expr {
        Expr::Str(s) => format!("\"{s}\""),
        Expr::Color(c) => c.clone(),
        Expr::Number(n, u) => format!("{}{u}", fmt_num(*n)),
        Expr::Ident(id) => id.clone(),
        Expr::Call(name, args) if name == "rgba" || name == "rgb" => {
            let vals: Vec<String> = args.iter().map(|a| expr_to_static_css(&a.value)).collect();
            format!("{name}({})", vals.join(","))
        }
        Expr::List(items) => items.iter().map(expr_to_static_css).collect::<Vec<_>>().join(", "),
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

fn make_text_extrusion_noglow(depth: i32) -> String {
    let mut parts = Vec::with_capacity(depth as usize + 2);
    parts.push("0 calc(-1px * var(--sc-depth,1)) 0 rgba(255,255,255,0.45)".to_string());
    for i in 1..=depth {
        let t = i as f32 / depth.max(1) as f32;
        let r = (185.0 - t * 155.0).round() as u8;
        let g = (205.0 - t * 155.0).round() as u8;
        let b = (225.0 - t * 140.0).round() as u8;
        parts.push(format!("calc({i}px * var(--sc-depth,1)) calc({i}px * var(--sc-depth,1)) 0 rgb({r},{g},{b})"));
    }
    let sh = (depth as f32 * 1.6).round() as i32;
    let bl = (depth as f32 * 2.0).round() as i32;
    parts.push(format!("calc({sh}px * var(--sc-depth,1)) calc({sh}px * var(--sc-depth,1)) calc({bl}px * var(--sc-depth,1)) rgba(0,0,0,0.42)"));
    parts.join(",")
}

fn make_text_extrusion(depth: i32, glow: &str) -> String {
    let mut parts = Vec::with_capacity(depth as usize + 3);
    parts.push("0 calc(-1px * var(--sc-depth,1)) 0 rgba(255,255,255,0.65)".to_string());
    for i in 1..=depth {
        let t = i as f32 / depth.max(1) as f32;
        let r = (185.0 - t * 155.0).round() as u8;
        let g = (205.0 - t * 155.0).round() as u8;
        let b = (225.0 - t * 140.0).round() as u8;
        parts.push(format!("calc({i}px * var(--sc-depth,1)) calc({i}px * var(--sc-depth,1)) 0 rgb({r},{g},{b})"));
    }
    let sh = (depth as f32 * 1.9).round() as i32;
    let bl = (depth as f32 * 2.4).round() as i32;
    parts.push(format!("calc({sh}px * var(--sc-depth,1)) calc({sh}px * var(--sc-depth,1)) calc({bl}px * var(--sc-depth,1)) rgba(0,0,0,0.72)"));
    parts.push(format!("0 0 calc(28px * var(--sc-depth,1)) {glow}"));
    parts.join(",")
}

fn make_slab_extrusion(depth: i32, dark: &str, edge: &str) -> String {
    let mut parts = Vec::with_capacity(depth as usize + 3);
    for i in 1..=depth {
        let col = if i <= 2 { edge } else { dark };
        parts.push(format!("0 calc({i}px * var(--sc-depth,1)) 0 {col}"));
    }
    let sh = depth * 2 + 10;
    let bl = depth * 3 + 20;
    parts.push(format!("0 calc({sh}px * var(--sc-depth,1)) calc({bl}px * var(--sc-depth,1)) rgba(0,0,0,0.58)"));
    parts.push("inset 0 1px 0 rgba(255,255,255,0.18)".to_string());
    parts.join(",")
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Span;

    #[test]
    fn url_allowlist_blocks_dangerous_schemes() {
        assert!(is_safe_url("https://example.com/app"));
        assert!(is_safe_url("http://localhost:8080"));
        assert!(is_safe_url("mailto:hi@example.com"));
        assert!(is_safe_url("tel:+1234567890"));
        assert!(is_safe_url("/about"));
        assert!(is_safe_url("./assets/pic.png"));
        assert!(is_safe_url("../shared/logo.png"));
        assert!(is_safe_url("#section"));
        assert!(is_safe_url("data:image/png;base64,iVBORw0KGgo="));
        assert!(!is_safe_url(""));
        assert!(!is_safe_url("javascript:alert(1)"));
        assert!(!is_safe_url("JaVa\tScRiPt:alert(1)"));
        assert!(!is_safe_url("vbscript:msgbox(1)"));
        assert!(!is_safe_url("data:text/html,<script>alert(1)</script>"));
        assert!(!is_safe_url("data:image/svg+xml,<svg onload=alert(1)>"));
        assert!(!is_safe_url("file:///etc/passwd"));
        assert!(!is_safe_url("ftp://example.com/a"));
    }

    #[test]
    fn css_func_blocks_injection_and_unbalanced_parens() {
        assert!(is_css_func("rgba(15, 23, 42, 0.5)"));
        assert!(is_css_func("linear-gradient(135deg, #000, #fff)"));
        assert!(is_css_func("color-mix(in srgb, #2563EB 20%, transparent)"));
        assert!(!is_css_func("rgba(0,0,0,0); background: url(evil)"));
        assert!(!is_css_func("var(--x)} body{display:none"));
        assert!(!is_css_func("rgba(0,0,0,1"));
        assert!(!is_css_func("url(javascript:alert(1))"));
        assert!(!is_css_func("expression(alert(1))"));
    }

    #[test]
    fn meta_fonts_escapes_and_sanitizes() {
        let prog = Program {
            uses: vec![],
            meta: vec![Prop {
                name: "fonts".into(),
                value: Expr::Str("Inter\"><script>alert(1)</script>:400,700".into()),
                span: Span { line: 1, col: 1 },
            }],
            theme: vec![],
            analytics: vec![],
            components: vec![],
            pages: vec![],
        };
        let head = build_head_extra(&prog, "Test", "Desc", "/");
        assert!(!head.contains("<script>"));
        assert!(head.contains("fonts.googleapis.com/css2?family="));
    }
}
