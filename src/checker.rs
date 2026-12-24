use std::collections::HashSet;
use crate::ast::*;

pub fn check_program(program: &Program) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut theme_keys: HashSet<&str> = program.theme.iter().map(|p| p.name.as_str()).collect();
    if program.theme.iter().any(|p| p.name == "preset") {
        for k in ["bg", "surface", "border", "fg", "muted", "accent", "font"] {
            theme_keys.insert(k);
        }
    }

    if program.pages.is_empty() {
        diags.push(Diagnostic {
            severity: "error",
            rule: "missing-page".into(),
            message: "No `page` block declared.".into(),
            line: 1,
            col: 1,
            fix_hint: "Add `page \"/\" { section hero { heading \"Hello\" } }`.".into(),
        });
    }

    let known_nodes: HashSet<&str> = [
        "section", "header", "nav", "footer", "divider", "link",
        "row", "stack", "grid", "card", "heading", "text", "badge", "button",
        "list", "item", "accordion", "video", "form", "icon", "chart", "alert",
        "modal", "drawer", "tabs", "tab", "toast", "for", "each", "if", "prose", "markdown", "theme_toggle", "chapter", "scroll_cue",
        "stage", "mini3d", "shader", "camera", "light.studio", "mesh", "model", "assembly", "shape", "part", "post", "overlay",
        "swatch", "file", "input", "textarea", "select", "toggle", "image", "table", "tr",
        "motion", "at",
    ]
    .into_iter()
    .collect();

    let known_meshes: HashSet<&str> = ["watch", "torus", "crystal", "sphere", "cube", "car"]
        .into_iter()
        .collect();

    for page in &program.pages {
        let mut states = HashSet::new();
        let mut owned_fetch_names: Vec<String> = Vec::new();
        for f in &page.fetches {
            if f.name.contains('-') {
                diags.push(Diagnostic {
                    severity: "error",
                    rule: "invalid-identifier".into(),
                    message: format!("Fetch name `{}` cannot contain `-`.", f.name),
                    line: f._span.line,
                    col: f._span.col,
                    fix_hint: format!("Use snake_case like `{}`.", f.name.replace('-', "_")),
                });
            }
            owned_fetch_names.push(f.name.clone());
            owned_fetch_names.push(format!("{}_loading", f.name));
            owned_fetch_names.push(format!("{}_error", f.name));
            owned_fetch_names.push(format!("{}_status", f.name));
            owned_fetch_names.push(format!("{}_ms", f.name));
        }
        for a in &page.apis {
            if a.name.contains('-') {
                diags.push(Diagnostic {
                    severity: "error",
                    rule: "invalid-identifier".into(),
                    message: format!("API name `{}` cannot contain `-`.", a.name),
                    line: a._span.line,
                    col: a._span.col,
                    fix_hint: format!("Use snake_case like `{}`.", a.name.replace('-', "_")),
                });
            }
            owned_fetch_names.push(a.name.clone());
            owned_fetch_names.push(format!("{}_loading", a.name));
            owned_fetch_names.push(format!("{}_error", a.name));
            owned_fetch_names.push(format!("{}_status", a.name));
            owned_fetch_names.push(format!("{}_ok", a.name));
            owned_fetch_names.push(format!("{}_data", a.name));
            owned_fetch_names.push(format!("{}_ms", a.name));
        }
        // Register optional form state prefix (e.g. `form (state: lead, ...)` -> lead_loading, lead_ok, lead_error, lead_status)
        collect_form_state_names(&page.nodes, &mut owned_fetch_names);
        for st in &page.states {
            if st.name.contains('-') {
                diags.push(Diagnostic {
                    severity: "error",
                    rule: "invalid-identifier".into(),
                    message: format!("State name `{}` cannot contain `-` (breaks generated JS).", st.name),
                    line: st.span.line,
                    col: st.span.col,
                    fix_hint: format!("Use snake_case like `{}`.", st.name.replace('-', "_")),
                });
            }
            if !states.insert(st.name.as_str()) {
                diags.push(Diagnostic {
                    severity: "error",
                    rule: "duplicate-state".into(),
                    message: format!("State `{}` is declared more than once.", st.name),
                    line: st.span.line,
                    col: st.span.col,
                    fix_hint: "Rename or remove the duplicate `state` declaration.".into(),
                });
            }
            check_expr(&st.init, &theme_keys, &states, st.span.line, st.span.col, &mut diags);
        }
        for n in &owned_fetch_names {
            states.insert(n.as_str());
        }

        let ctx = CheckCtx {
            theme_keys: &theme_keys,
            states: &states,
            known_nodes: &known_nodes,
            known_meshes: &known_meshes,
        };
        for node in &page.nodes {
            check_node(node, &ctx, false, false, &mut diags);
        }
        if page.route.split('/').any(|s| s == "..") {
            diags.push(Diagnostic {
                severity: "warning",
                rule: "unsafe-route".into(),
                message: format!("Route `{}` contains `..` segments which will be stripped during build.", page.route),
                line: page._span.line,
                col: page._span.col,
                fix_hint: "Use clean relative routes like `/about` or `/docs/start`.".into(),
            });
        }
    }

    diags
}

struct CheckCtx<'a> {
    theme_keys: &'a HashSet<&'a str>,
    states: &'a HashSet<&'a str>,
    known_nodes: &'a HashSet<&'a str>,
    known_meshes: &'a HashSet<&'a str>,
}

fn check_node(
    node: &Node,
    ctx: &CheckCtx<'_>,
    in_stage: bool,
    in_model: bool,
    diags: &mut Vec<Diagnostic>,
) {
    let theme_keys = ctx.theme_keys;
    let states = ctx.states;
    let known_nodes = ctx.known_nodes;
    let known_meshes = ctx.known_meshes;
    if !known_nodes.contains(node.kind.as_str()) {
        diags.push(Diagnostic {
            severity: "error",
            rule: "unknown-node".into(),
            message: format!("Unknown node `{}`.", node.kind),
            line: node.span.line,
            col: node.span.col,
            fix_hint: "Use one of: section, row, stack, grid, card, heading, text, badge, button, stage, camera, light.studio, mesh, model, assembly, part, post.".into(),
        });
    }

    let is_stage_child = matches!(node.kind.as_str(), "camera" | "light.studio" | "mesh" | "model" | "assembly" | "post");
    if is_stage_child && !in_stage {
        diags.push(Diagnostic {
            severity: "error",
            rule: "stage-child-outside-stage".into(),
            message: format!("`{}` must be placed inside a `stage {{ ... }}` block.", node.kind),
            line: node.span.line,
            col: node.span.col,
            fix_hint: "Wrap this node inside `stage (ratio: 1) { ... }`.".into(),
        });
    }

    if (node.kind == "part" || node.kind == "shape") && !in_model {
        diags.push(Diagnostic {
            severity: "error",
            rule: "part-outside-model".into(),
            message: format!("`{}` must be placed inside a `model`, `assembly`, or `mesh` block.", node.kind),
            line: node.span.line,
            col: node.span.col,
            fix_hint: format!("Wrap `{} \"body\" (...)` inside `model \"...\" {{ ... }}` or `assembly \"car\" {{ ... }}`.", node.kind),
        });
    }

    if node.kind == "mesh"
        && let Some(label) = &node.label
        && !known_meshes.contains(label.as_str())
    {
        diags.push(Diagnostic {
            severity: "warning",
            rule: "unknown-mesh".into(),
            message: format!("Unknown procedural mesh `{label}` (falling back to `watch`)."),
            line: node.span.line,
            col: node.span.col,
            fix_hint: "Use one of: \"watch\", \"torus\", \"crystal\", \"sphere\", \"cube\".".into(),
        });
    }

    if let Some(label) = &node.label {
        // Skip `{state}` check inside raw Markdown `prose` / `markdown` blocks (code blocks may contain `{}`)
        if node.kind == "prose" || node.kind == "markdown" {
            // do not validate code braces inside markdown
        } else {
        // Check {state} interpolations in text/heading/badge/button
        let mut chars = label.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '{' {
                let mut name = String::new();
                while let Some(&nc) = chars.peek() {
                    if nc == '}' {
                        chars.next();
                        break;
                    }
                    name.push(nc);
                    chars.next();
                }
                let trimmed = name.trim();
                let root = trimmed.split('.').next().unwrap_or(trimmed);
                if !trimmed.is_empty() && !states.contains(trimmed) && !states.contains(root) {
                    diags.push(Diagnostic {
                        severity: "error",
                        rule: "unknown-state".into(),
                        message: format!("Text interpolation `{{{trimmed}}}` references undeclared state `{trimmed}`."),
                        line: node.span.line,
                        col: node.span.col,
                        fix_hint: format!("Declare `state {trimmed} = 0` at the top of `page`."),
                    });
                }
            }
        }
        }
    }

    for p in &node.props {
        if node.kind == "form" && p.name == "state" {
            // `form (state: prefix)` declares prefix_loading / prefix_ok / prefix_error / prefix_status
            continue;
        }
        if p.name == "motion"
            && let Expr::Call(fn_name, _) = &p.value
            && fn_name != "spring"
        {
            diags.push(Diagnostic {
                severity: "error",
                rule: "unknown-motion".into(),
                message: format!("Unknown motion function `{fn_name}`."),
                line: p.span.line,
                col: p.span.col,
                fix_hint: "Use `motion: spring(stiffness: 320, damping: 22)`.".into(),
            });
        }
        check_expr(&p.value, theme_keys, states, p.span.line, p.span.col, diags);
    }

    for stmt in node.on_click.iter().chain(node.on_submit.iter()).chain(node.on_success.iter()).chain(node.on_error.iter()).chain(node.on_close.iter()) {
        if !states.contains(stmt.target.as_str()) {
            diags.push(Diagnostic {
                severity: "error",
                rule: "unknown-state".into(),
                message: format!("Event handler writes to undeclared state `{}`.", stmt.target),
                line: stmt.span.line,
                col: stmt.span.col,
                fix_hint: format!("Declare `state {} = ...` at the top of `page`.", stmt.target),
            });
        }
        check_expr(&stmt.value, theme_keys, states, stmt.span.line, stmt.span.col, diags);
    }

    let child_in_stage = in_stage || node.kind == "stage";
    let child_in_model = in_model || matches!(node.kind.as_str(), "model" | "assembly" | "mesh");
    let mut child_states_owned;
    let child_states = if (node.kind == "for" || node.kind == "each") && node.label.is_some() {
        child_states_owned = states.clone();
        if let Some(alias) = &node.label {
            child_states_owned.insert(alias.as_str());
        }
        &child_states_owned
    } else {
        states
    };
    for child in &node.children {
        let child_ctx = CheckCtx { states: child_states, ..*ctx };
        check_node(child, &child_ctx, child_in_stage, child_in_model, diags);
    }
}

fn check_expr(
    expr: &Expr,
    theme_keys: &HashSet<&str>,
    states: &HashSet<&str>,
    line: usize,
    col: usize,
    diags: &mut Vec<Diagnostic>,
) {
    match expr {
        Expr::Member(obj, field) => {
            if obj == "theme" && !theme_keys.contains(field.as_str()) {
                diags.push(Diagnostic {
                    severity: "error",
                    rule: "unknown-theme-token".into(),
                    message: format!("Unknown theme token `theme.{field}`."),
                    line,
                    col,
                    fix_hint: format!("Add `{field}: #FFFFFF` inside `theme {{ ... }}`."),
                });
            }
        }
        Expr::Ident(id) => {
            let reserved = [
                "center", "start", "end", "between", "around", "left", "right", "top", "bottom",
                "mobile", "sans", "sans-serif", "serif", "monospace", "soft", "none",
                "fullscreen", "top-left", "bottom-center", "contain", "cover",
                "agx", "aces", "studio", "cinematic", "neon", "noir", "3d", "flat",
                "slide-up", "slide-left", "slide-right", "fly-in", "zoom-in", "flip-in",
                "arc-in", "twist-arc", "float", "stretch", "squeeze", "pulse", "orbit-arc",
                "x", "y", "z", "lathe", "bevel", "extrude", "tube", "sphere", "drop", "splash", "blob",
                "carpaint", "chrome", "glass", "matte", "carbon", "emissive", "gold", "copper", "cream", "subsurface", "paper", "litho",
                "reflective", "grid", "shadow-catcher", "void", "auto",
                "timer", "scroll", "click", "pointer", "pingpong", "email", "tel", "url", "password", "number", "search", "range",
                "check", "star", "bolt", "shield", "dot", "blank", "self", "submit", "button",
                "evenly", "transparent", "zoom", "shrink", "follow", "ring", "core", "prism", "orb", "capsule", "can", "lid", "bottle", "box", "swirl", "ribbon", "clip-up", "clip-circle", "fade", "clean", "extruded", "softbox", "full", "none", "behind", "back", "front", "top", "diagonal", "wave", "chevron",
                "bar", "line", "doughnut", "pie", "info", "success", "warning", "danger",
                "light", "minimal", "corporate", "editorial", "bootstrap", "dark", "striped", "cards", "auto", "pills", "underline", "swatches",
                "json", "GET", "POST", "PUT", "PATCH", "DELETE", "get", "post", "put", "patch", "delete",
                "open", "asc", "desc",
            ];
            if !states.contains(id.as_str()) && !reserved.contains(&id.as_str()) {
                diags.push(Diagnostic {
                    severity: "warning",
                    rule: "unknown-identifier".into(),
                    message: format!("Identifier `{id}` is not a declared state or keyword."),
                    line,
                    col,
                    fix_hint: format!("If `{id}` is reactive state, declare `state {id} = 0`."),
                });
            }
        }
        Expr::Tuple(items) | Expr::List(items) => {
            for item in items {
                check_expr(item, theme_keys, states, line, col, diags);
            }
        }
        Expr::Call(_, args) | Expr::Object(args) => {
            for prop in args {
                check_expr(&prop.value, theme_keys, states, prop.span.line, prop.span.col, diags);
            }
        }
        Expr::UnaryNeg(e) | Expr::UnaryNot(e) => check_expr(e, theme_keys, states, line, col, diags),
        Expr::Binary(_, a, b) => {
            check_expr(a, theme_keys, states, line, col, diags);
            check_expr(b, theme_keys, states, line, col, diags);
        }
        Expr::Ternary { cond, then_expr, else_expr } => {
            check_expr(cond, theme_keys, states, line, col, diags);
            check_expr(then_expr, theme_keys, states, line, col, diags);
            check_expr(else_expr, theme_keys, states, line, col, diags);
        }
        _ => {}
    }
}

fn collect_form_state_names(nodes: &[Node], out: &mut Vec<String>) {
    for n in nodes {
        if n.kind == "form"
            && let Some(p) = n.props.iter().find(|p| p.name == "state")
            && let Expr::Ident(s) | Expr::Str(s) = &p.value
        {
            out.push(s.clone());
            out.push(format!("{s}_loading"));
            out.push(format!("{s}_error"));
            out.push(format!("{s}_ok"));
            out.push(format!("{s}_status"));
            out.push(format!("{s}_ms"));
        }
        if !n.children.is_empty() {
            collect_form_state_names(&n.children, out);
        }
    }
}
