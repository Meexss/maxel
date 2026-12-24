mod ast;
mod checker;
mod codegen;
mod lexer;
mod parser;
mod runtimes;

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use ast::{Diagnostic, Program, json_escape};

fn is_safe_relative_include(raw: &str, base_dir: &Path) -> bool {
    if raw.is_empty() || raw.contains(':') || raw.contains('\0') {
        return false;
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return false;
    }
    if raw.split(['/', '\\']).any(|seg| seg == "..") {
        return false;
    }
    let joined = base_dir.join(raw);
    if let (Ok(canon_base), Ok(canon_target)) = (fs::canonicalize(base_dir), fs::canonicalize(&joined)) {
        return canon_target.starts_with(&canon_base);
    }
    true
}

fn preprocess_imports(
    file: &Path,
    visited: &mut std::collections::HashSet<PathBuf>,
    depth: usize,
) -> Result<String, Vec<Diagnostic>> {
    if depth > 16 {
        return Err(vec![Diagnostic {
            severity: "error",
            rule: "import-depth".into(),
            message: format!("Import nesting exceeded maximum depth (16) at `{}`.", file.display()),
            line: 1,
            col: 1,
            fix_hint: "Break circular or deeply nested `import` chains.".into(),
        }]);
    }
    let canon = fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    if !visited.insert(canon) {
        return Ok(String::new());
    }
    let src = fs::read_to_string(file).map_err(|e| {
        vec![Diagnostic {
            severity: "error",
            rule: "io-error".into(),
            message: format!("Cannot read `{}`: {e}", file.display()),
            line: 1,
            col: 1,
            fix_hint: "Check that the file path exists and is readable UTF-8.".into(),
        }]
    })?;
    let base_dir = file.parent().unwrap_or_else(|| Path::new("."));
    let mut out = String::with_capacity(src.len());
    for (line_idx, line) in src.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("import ") {
            let rest = rest.trim();
            if let Some(after_q) = rest.strip_prefix('"')
                && let Some(end_q) = after_q.find('"') {
                    let rel = &after_q[..end_q];
                    if !is_safe_relative_include(rel, base_dir) {
                        return Err(vec![Diagnostic {
                            severity: "error",
                            rule: "unsafe-import".into(),
                            message: format!("Unsafe import path `{rel}`."),
                            line: line_idx + 1,
                            col: 1,
                            fix_hint: "Use a relative path inside your project like `import \"parts/cards.maxel\"`.".into(),
                        }]);
                    }
                    let inc_path = base_dir.join(rel);
                    let included = preprocess_imports(&inc_path, visited, depth + 1)?;
                    out.push_str(&included);
                    out.push('\n');
                    continue;
                }
        }
        // Support build-time Markdown loading: `prose (src: "assets/guide.md")`
        if let Some(after_prose) = trimmed.strip_prefix("prose").or_else(|| trimmed.strip_prefix("markdown")) {
            let ap = after_prose.trim();
            if let Some(inner) = ap.strip_prefix('(').and_then(|s| s.strip_suffix(')'))
                && let Some(src_kv) = inner.trim().strip_prefix("src:") {
                    let sq = src_kv.trim();
                    if let Some(raw_path) = sq.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                        if !is_safe_relative_include(raw_path, base_dir) {
                            return Err(vec![Diagnostic {
                                severity: "error",
                                rule: "unsafe-import".into(),
                                message: format!("Unsafe markdown path `{raw_path}`."),
                                line: line_idx + 1,
                                col: 1,
                                fix_hint: "Use a relative path inside your project like `prose (src: \"assets/guide.md\")`.".into(),
                            }]);
                        }
                        let md_path = base_dir.join(raw_path);
                        let md_text = fs::read_to_string(&md_path).map_err(|e| {
                            vec![Diagnostic {
                                severity: "error",
                                rule: "io-error".into(),
                                message: format!("Cannot read markdown `{}`: {e}", md_path.display()),
                                line: line_idx + 1,
                                col: 1,
                                fix_hint: "Check that the `.md` file exists relative to your `.maxel` file.".into(),
                            }]
                        })?;
                        let canon_md = fs::canonicalize(&md_path).unwrap_or(md_path);
                        visited.insert(canon_md);
                        let safe_md = md_text.replace("\"\"\"", "'''");
                        out.push_str(&format!("prose \"\"\"{safe_md}\"\"\"\n"));
                        continue;
                    }
                }
        }
        out.push_str(line);
        out.push('\n');
    }
    Ok(out)
}

fn compile_source_with_deps(file: &Path) -> Result<(Program, Vec<Diagnostic>, Vec<PathBuf>), Vec<Diagnostic>> {
    let mut visited = std::collections::HashSet::new();
    let src = preprocess_imports(file, &mut visited, 0)?;
    let deps: Vec<PathBuf> = visited.into_iter().collect();

    let tokens = lexer::tokenize(&src).map_err(|e| {
        vec![Diagnostic {
            severity: "error",
            rule: "lex-error".into(),
            message: e.message,
            line: e.span.line,
            col: e.span.col,
            fix_hint: e.fix_hint,
        }]
    })?;

    let mut parser = parser::Parser::new(tokens);
    let program = parser.parse_program().map_err(|e| {
        vec![Diagnostic {
            severity: "error",
            rule: "parse-error".into(),
            message: e.message,
            line: e.span.line,
            col: e.span.col,
            fix_hint: e.fix_hint,
        }]
    })?;

    let diags = checker::check_program(&program);
    Ok((program, diags, deps))
}

fn compile_source(file: &Path) -> Result<(Program, Vec<Diagnostic>), Vec<Diagnostic>> {
    compile_source_with_deps(file).map(|(p, d, _)| (p, d))
}

fn print_diags(diags: &[Diagnostic], file: &Path, json: bool) {
    let has_errors = diags.iter().any(|d| d.severity == "error");
    if json {
        let items: Vec<String> = diags
            .iter()
            .map(|d| {
                format!(
                    "{{\"severity\":\"{}\",\"rule\":\"{}\",\"file\":\"{}\",\"line\":{},\"col\":{},\"message\":\"{}\",\"fix_hint\":\"{}\"}}",
                    d.severity,
                    json_escape(&d.rule),
                    json_escape(&file.display().to_string()),
                    d.line,
                    d.col,
                    json_escape(&d.message),
                    json_escape(&d.fix_hint)
                )
            })
            .collect();
        println!("{{\"ok\":{},\"diagnostics\":[{}]}}", !has_errors, items.join(","));
    } else if diags.is_empty() {
        println!("✓ {} — OK (0 errors, 0 warnings)", file.display());
    } else {
        for d in diags {
            let icon = if d.severity == "error" { "✗" } else { "!" };
            println!(
                "{icon} [{}] {}:{}:{} — {}\n  hint: {}",
                d.rule,
                file.display(),
                d.line,
                d.col,
                d.message,
                d.fix_hint
            );
        }
    }
}

fn collect_dir_mtime_sig(dir: &Path, acc: &mut u128) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_dir_mtime_sig(&p, acc);
            } else if let Ok(m) = fs::metadata(&p).and_then(|m| m.modified())
                && let Ok(d) = m.duration_since(SystemTime::UNIX_EPOCH) {
                    *acc = acc.wrapping_add(d.as_nanos()).wrapping_mul(31);
                }
        }
    }
}

fn watch_signature(input: &Path, deps: &[PathBuf]) -> u128 {
    let mut sig: u128 = 17;
    if let Ok(m) = fs::metadata(input).and_then(|m| m.modified())
        && let Ok(d) = m.duration_since(SystemTime::UNIX_EPOCH) {
            sig = sig.wrapping_add(d.as_nanos());
        }
    for dep in deps {
        if let Ok(m) = fs::metadata(dep).and_then(|m| m.modified())
            && let Ok(d) = m.duration_since(SystemTime::UNIX_EPOCH) {
                sig = sig.wrapping_add(d.as_nanos()).wrapping_mul(31);
            }
    }
    if let Some(parent) = input.parent() {
        let assets = parent.join("assets");
        if assets.is_dir() {
            collect_dir_mtime_sig(&assets, &mut sig);
        }
    }
    sig
}

fn serve_dev(input: &Path, out_dir: &Path, port: u16, backend: &str) -> Result<(), String> {
    let mut watched_deps: Vec<PathBuf> = Vec::new();
    let do_build = |deps_out: &mut Vec<PathBuf>| -> bool {
        let t0 = Instant::now();
        match compile_source_with_deps(input) {
            Ok((prog, diags, deps)) => {
                *deps_out = deps;
                let has_err = diags.iter().any(|d| d.severity == "error");
                print_diags(&diags, input, false);
                if !has_err {
                    match codegen::build_to_dir_with_backend(&prog, out_dir, backend) {
                        Ok(st) => {
                            copy_assets_if_present(input, out_dir);
                            let mut wp = Vec::new();
                            if st.stage_js_bytes > 0 { wp.push(format!("stage.js {} B", st.stage_js_bytes)); }
                            if st.mini3d_bytes > 0 { wp.push(format!("mini3d.js {} B", st.mini3d_bytes)); }
                            if st.shader_bytes > 0 { wp.push(format!("shader.js {} B", st.shader_bytes)); }
                            let wsum = if wp.is_empty() { "stage 0 B".to_string() } else { wp.join(", ") };
                            println!(
                                "⚡ Rebuilt in {:.1} ms → {} (html {} B, css {} B, js {} B, {wsum})",
                                t0.elapsed().as_secs_f64() * 1000.0,
                                out_dir.display(),
                                st.html_bytes,
                                st.css_bytes,
                                st.js_bytes
                            );
                            return true;
                        }
                        Err(e) => eprintln!("Build error: {e}"),
                    }
                }
            }
            Err(diags) => print_diags(&diags, input, false),
        }
        false
    };

    do_build(&mut watched_deps);
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("Cannot bind 127.0.0.1:{port}: {e}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("set_nonblocking failed: {e}"))?;
    println!("🌐 Maxel dev server (multi-threaded): http://127.0.0.1:{port}/  (Ctrl+C to stop)");

    let mut last_sig = watch_signature(input, &watched_deps);
    let sse_clients: std::sync::Arc<std::sync::Mutex<Vec<std::net::TcpStream>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let live_reload_script = "<script>(()=>{try{const es=new EventSource('/__maxel/events');es.onmessage=(e)=>{if(e.data==='reload')location.reload();};}catch(_){}})();</script></body>";

    loop {
        let cur_sig = watch_signature(input, &watched_deps);
        if cur_sig != last_sig {
            last_sig = cur_sig;
            if do_build(&mut watched_deps) {
                last_sig = watch_signature(input, &watched_deps);
                if let Ok(mut guard) = sse_clients.lock() {
                    guard.retain_mut(|s| s.write_all(b"data: reload\n\n").is_ok());
                }
            }
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let root = out_dir.to_path_buf();
                let sse_ref = sse_clients.clone();
                std::thread::spawn(move || {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_nodelay(true);
                    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
                    let mut req_buf = Vec::with_capacity(2048);
                    let mut chunk = [0u8; 1024];
                    loop {
                        match stream.read(&mut chunk) {
                            Ok(0) => return,
                            Ok(n) => {
                                req_buf.extend_from_slice(&chunk[..n]);
                                if req_buf.windows(4).any(|w| w == b"\r\n\r\n") || req_buf.len() >= 16384 {
                                    break;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                    if req_buf.is_empty() { return; }
                    let req = String::from_utf8_lossy(&req_buf);
                    let path = req
                        .lines()
                        .next()
                        .and_then(|l| l.split_whitespace().nth(1))
                        .unwrap_or("/");
                    let clean = path.split('?').next().unwrap_or("/");
                    if clean == "/__maxel/events" {
                        let sse_hdr = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n: connected\n\n";
                        if stream.write_all(sse_hdr.as_bytes()).is_ok() {
                            let _ = stream.flush();
                            let _ = stream.set_nonblocking(true);
                            if let Ok(mut guard) = sse_ref.lock() {
                                guard.push(stream);
                            }
                        }
                        return;
                    }
                    if clean == "/favicon.ico" && !root.join("favicon.ico").is_file() {
                        let _ = stream.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nCache-Control: max-age=86400\r\nConnection: close\r\n\r\n");
                        let _ = stream.flush();
                        let _ = stream.shutdown(std::net::Shutdown::Write);
                        return;
                    }
                    let has_traversal = clean.split('/').any(|seg| seg == "..") || clean.contains('\\');
                    let rel = if has_traversal {
                        String::new()
                    } else if clean == "/" {
                        "index.html".to_string()
                    } else {
                        let trimmed = clean.trim_start_matches('/').trim_end_matches('/');
                        let direct = root.join(trimmed);
                        if direct.is_file() {
                            trimmed.to_string()
                        } else if direct.join("index.html").is_file() {
                            format!("{trimmed}/index.html")
                        } else {
                            trimmed.to_string()
                        }
                    };
                    let canon_root = fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
                    let target = if rel.is_empty() { PathBuf::new() } else { root.join(&rel) };
                    let canon_target = if !rel.is_empty() { fs::canonicalize(&target).ok() } else { None };
                    let safe_file = canon_target.filter(|t| t.is_file() && t.starts_with(&canon_root));
                    let (status, mime, mut body) = if let Some(target) = safe_file {
                        let bytes = fs::read(&target).unwrap_or_default();
                        let mime = match target.extension().and_then(|e| e.to_str()).unwrap_or("") {
                            "html" => "text/html; charset=utf-8",
                            "css" => "text/css; charset=utf-8",
                            "js" => "text/javascript; charset=utf-8",
                            "xml" => "application/xml; charset=utf-8",
                            "json" => "application/json; charset=utf-8",
                            "svg" => "image/svg+xml",
                            "ico" => "image/x-icon",
                            "webp" => "image/webp",
                            "png" => "image/png",
                            "jpg" | "jpeg" => "image/jpeg",
                            "glb" => "model/gltf-binary",
                            "gltf" => "model/gltf+json",
                            "woff2" => "font/woff2",
                            _ => "application/octet-stream",
                        };
                        ("200 OK", mime, bytes)
                    } else if root.join("404.html").is_file() {
                        ("404 Not Found", "text/html; charset=utf-8", fs::read(root.join("404.html")).unwrap_or_default())
                    } else {
                        ("404 Not Found", "text/plain; charset=utf-8", b"Not Found".to_vec())
                    };
                    if mime.starts_with("text/html")
                        && let Ok(html_str) = String::from_utf8(body.clone()) {
                            let patched = html_str.replace("</body>", live_reload_script);
                            body = patched.into_bytes();
                        }
                    let header = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.write_all(&body);
                    let _ = stream.flush();
                    let _ = stream.shutdown(std::net::Shutdown::Write);
                    let mut drain = [0u8; 64];
                    let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(80)));
                    let _ = stream.read(&mut drain);
                });
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            Err(_) => {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
        }
    }
}

fn find_headless_browser() -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(windows) {
        &[
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        ]
    } else {
        &[
            "/usr/bin/google-chrome",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/usr/bin/microsoft-edge",
        ]
    };
    for c in candidates {
        let p = PathBuf::from(c);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.is_dir() { return Ok(()); }
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), &to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn copy_assets_if_present(input_file: &Path, out_dir: &Path) {
    if let Some(parent) = input_file.parent() {
        let assets = parent.join("assets");
        if assets.is_dir() {
            let _ = copy_dir_all(&assets, &out_dir.join("assets"));
        }
    }
}

fn init_project(dir: &Path, template: &str) -> Result<(), String> {
    if !matches!(template, "web" | "bootstrap" | "blog" | "3d") {
        return Err(format!("Unknown template `{template}`. Use one of: web, bootstrap, blog, 3d."));
    }
    fs::create_dir_all(dir.join("assets")).map_err(|e| format!("Cannot create dir: {e}"))?;
    let starter = match template {
        "bootstrap" => r##"use "bootstrap"
use "bootstrap-icons"

meta {
  title: "My Maxel + Bootstrap Site"
  lang: "en"
  description: "Clean Bootstrap 5 site compiled with Maxel — zero npm."
  fonts: "Inter:400,600,700,800"
}

theme {
  preset: "bootstrap"
}

page "/" {
  state clicks = 0

  header (class: "navbar bg-white border-bottom px-4 py-3", sticky: top) {
    link "Brand" (href: "/", class: "navbar-brand fw-bold m-0 text-primary")
    nav (class: "gap-3") {
      link "Features" (href: "#features", class: "nav-link text-secondary p-0")
      button "Action ({clicks})" (class: "btn btn-primary btn-sm", on click { clicks += 1 })
    }
  }

  section hero (class: "container py-5", gap: 18, maxWidth: 1140) {
    heading "Simple web with Bootstrap 5" (level: 1, class: "display-5 fw-bold text-dark")
    text "Edit app.maxel and save — Maxel rebuilds in ~3 ms with live reload." (class: "lead text-secondary", maxWidth: 60ch)
    alert "Bootstrap 5 and Bootstrap Icons loaded cleanly with zero node_modules." (variant: info)
  }
}
"##,
        "blog" => r##"meta {
  title: "My Maxel Blog"
  lang: "en"
  description: "Clean editorial blog built with Maxel."
  fonts: "Inter:400,500,600,700,800"
}

theme {
  preset: "editorial"
}

page "/" {
  section hero (pad: 48..72, gap: 16, maxWidth: 760) {
    badge "JOURNAL" (bg: #CCFBF1, color: #0F766E, radius: 999)
    heading "Simple, readable publishing" (level: 1, size: 36..54, weight: 800, color: theme.fg)
    text "Zero frameworks, zero node_modules, clean semantic HTML." (color: theme.muted, size: 17..19)
  }
}
"##,
        "3d" => r##"meta {
  title: "My Maxel 3D App"
  lang: "en"
  description: "Optional 3D UI & WebGL2 showcase built with Maxel."
}

theme {
  preset: "dark"
}

page "/" {
  state title = "HELLO 3D"
  state clicks = 0

  section hero (pad: 48..80) {
    stack (gap: 24, align: center) {
      badge "MAXEL · OPTIONAL 3D MODULE" (bg: rgba(94, 234, 212, 0.14), color: theme.accent, radius: 999)
      heading "{title}" (mode: 3d, depth: 16, tilt: 12, size: 44..84, weight: 900, glow: theme.accent, align: center)
      row (gap: 16, align: end, collapse: mobile) {
        input "Live 3D Title" (mode: 3d, depth: 10, bind: title, glow: theme.accent)
        button "Clicks: {clicks}" (mode: 3d, depth: 8, bg: theme.accent, color: #071012, radius: 12, pad: (14, 22), on click { clicks += 1 })
      }
    }
  }
}
"##,
        _ => r##"meta {
  title: "My Maxel Site"
  lang: "en"
  description: "Fast, readable website compiled by Maxel — zero node_modules."
  fonts: "Inter:400,500,600,700,800"
}

theme {
  preset: "light"
}

page "/" {
  state count = 0

  header (sticky: top, bg: #FFFFFF, border: #E2E8F0, pad: (14, 28)) {
    link "Maxel App" (href: "/", weight: 800, size: 17, color: theme.fg)
    nav (gap: 18) {
      link "Features" (href: "#features", color: theme.muted, size: 14.5)
      link "FAQ" (href: "#faq", color: theme.muted, size: 14.5)
    }
  }

  section hero (pad: 48..76, gap: 18, maxWidth: 960) {
    badge "MAXEL v0.12 · 0 B WEBGL" (bg: #EFF6FF, color: #1D4ED8, radius: 999)
    heading "Clean websites, written once." (level: 1, size: 36..56, weight: 800, color: theme.fg)
    text "Add use bootstrap, use lucide, or use chart.js when you need them — or add optional 3D later." (color: theme.muted, size: 17..19, maxWidth: 60ch)
    button "Clicks: {count}" (bg: theme.accent, color: #FFFFFF, radius: 10, pad: (11, 20), on click { count += 1 })
  }
}
"##,
    };
    let app_path = dir.join("app.maxel");
    if app_path.exists() {
        return Err(format!("`{}` already exists.", app_path.display()));
    }
    fs::write(&app_path, starter).map_err(|e| e.to_string())?;
    println!("✓ Created {} (template: {template})\n\nNext steps:\n  maxel dev {} -p 4173\n  maxel build {} -o dist", app_path.display(), app_path.display(), app_path.display());
    Ok(())
}

fn count_nodes(nodes: &[ast::Node], total: &mut usize, stages: &mut usize, mini3d: &mut usize, motions: &mut usize, headings: &mut usize, images_no_alt: &mut usize) {
    for n in nodes {
        *total += 1;
        match n.kind.as_str() {
            "stage" => *stages += 1,
            "mini3d" => *mini3d += 1,
            "motion" => *motions += 1,
            "heading" => *headings += 1,
            "image" => {
                let has_alt = n.label.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false)
                    || n.props.iter().any(|p| p.name == "alt");
                if !has_alt { *images_no_alt += 1; }
            }
            _ => {}
        }
        count_nodes(&n.children, total, stages, mini3d, motions, headings, images_no_alt);
    }
}

fn print_stats(prog: &Program, file: &Path, json: bool) {
    let mut nodes = 0usize;
    let mut stages = 0usize;
    let mut mini3d = 0usize;
    let mut motions = 0usize;
    let mut headings = 0usize;
    let mut images_no_alt = 0usize;
    let mut states = 0usize;
    for p in &prog.pages {
        states += p.states.len();
        count_nodes(&p.nodes, &mut nodes, &mut stages, &mut mini3d, &mut motions, &mut headings, &mut images_no_alt);
    }
    let has_desc = prog.meta.iter().any(|p| p.name == "description");
    let has_url = prog.meta.iter().any(|p| p.name == "url");
    let has_og_img = prog.meta.iter().any(|p| p.name == "image");
    if json {
        println!(
            "{{\"file\":\"{}\",\"pages\":{},\"states\":{},\"nodes\":{},\"stages\":{},\"mini3d\":{},\"motions\":{},\"headings\":{},\"seo\":{{\"description\":{},\"url\":{},\"og_image\":{},\"images_missing_alt\":{}}}}}",
            json_escape(&file.display().to_string()),
            prog.pages.len(), states, nodes, stages, mini3d, motions, headings,
            has_desc, has_url, has_og_img, images_no_alt
        );
    } else {
        println!(
            "📊 {} — {} page(s), {} state(s), {} node(s)\n   3D: {} stage(s), {} mini3d, {} motion(s)\n   SEO: description={}, canonical/url={}, og:image={}, missing alt={}",
            file.display(), prog.pages.len(), states, nodes, stages, mini3d, motions,
            if has_desc { "✓" } else { "✗" },
            if has_url { "✓" } else { "✗" },
            if has_og_img { "✓" } else { "✗" },
            images_no_alt
        );
    }
}

fn usage() {
    println!(
        "maxel v2.2.0 — zero-dependency declarative Web & optional WebGL2 DSL (list push/remove/pop, runtimes.rs module, shared multi-page runtime, lexer count-1 fix, clippy-clean)\n\n\
         USAGE:\n  \
           maxel init  <dir> [--template web|bootstrap|blog|3d]\n  \
           maxel check <file.maxel> [--json]\n  \
           maxel stats <file.maxel> [--json]\n  \
           maxel build <file.maxel> [-o dist] [--target web|mcp-app] [--backend auto|webgpu|webgl2]\n  \
           maxel snap  <file.maxel> [-o snap.png] [--width 1280] [--height 800] [--json]\n  \
           maxel dev   <file.maxel> [-o dist] [-p 4173] [--backend auto|webgpu|webgl2]"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        return;
    }
    let cmd = args[0].as_str();
    match cmd {
        "--version" | "-V" | "-v" | "version" => {
            println!("maxel {}", env!("CARGO_PKG_VERSION"));
        }
        "init" => {
            let dir = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("my-maxel-app"));
            let mut template = "web";
            let mut i = 2;
            while i < args.len() {
                if (args[i] == "--template" || args[i] == "-t") && i + 1 < args.len() {
                    template = args[i + 1].as_str();
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if let Err(e) = init_project(&dir, template) {
                eprintln!("✗ {e}");
                std::process::exit(1);
            }
        }
        "check" => {
            let file = match args.get(1) {
                Some(f) => PathBuf::from(f),
                None => { usage(); std::process::exit(2); }
            };
            let json = args.iter().any(|a| a == "--json");
            match compile_source(&file) {
                Ok((_, diags)) => {
                    let has_err = diags.iter().any(|d| d.severity == "error");
                    print_diags(&diags, &file, json);
                    if has_err { std::process::exit(1); }
                }
                Err(diags) => {
                    print_diags(&diags, &file, json);
                    std::process::exit(1);
                }
            }
        }
        "stats" => {
            let file = match args.get(1) {
                Some(f) => PathBuf::from(f),
                None => { usage(); std::process::exit(2); }
            };
            let json = args.iter().any(|a| a == "--json");
            match compile_source(&file) {
                Ok((prog, diags)) => {
                    if diags.iter().any(|d| d.severity == "error") {
                        print_diags(&diags, &file, json);
                        std::process::exit(1);
                    }
                    print_stats(&prog, &file, json);
                }
                Err(diags) => {
                    print_diags(&diags, &file, json);
                    std::process::exit(1);
                }
            }
        }
        "build" => {
            let file = match args.get(1) {
                Some(f) => PathBuf::from(f),
                None => { usage(); std::process::exit(2); }
            };
            let mut out = PathBuf::from("dist");
            let mut backend = String::from("auto");
            let mut target = String::from("web");
            let mut out_set = false;
            let mut i = 2;
            while i < args.len() {
                if (args[i] == "-o" || args[i] == "--out") && i + 1 < args.len() {
                    out = PathBuf::from(&args[i + 1]);
                    out_set = true;
                    i += 2;
                } else if args[i] == "--backend" && i + 1 < args.len() {
                    backend = args[i + 1].clone();
                    i += 2;
                } else if args[i] == "--target" && i + 1 < args.len() {
                    target = args[i + 1].clone();
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if target != "web" && target != "mcp-app" {
                eprintln!("✗ Unknown target `{target}`. Use `web` or `mcp-app`.");
                std::process::exit(1);
            }
            let t0 = Instant::now();
            match compile_source(&file) {
                Ok((prog, diags)) => {
                    let has_err = diags.iter().any(|d| d.severity == "error");
                    print_diags(&diags, &file, false);
                    if has_err { std::process::exit(1); }
                    if target == "mcp-app" {
                        let out_file = if out_set { out } else { PathBuf::from("widget.html") };
                        match codegen::compile_inline_html(&prog) {
                            Ok(html) => {
                                if let Some(parent) = out_file.parent()
                                    && !parent.as_os_str().is_empty() {
                                        let _ = fs::create_dir_all(parent);
                                    }
                                if let Err(e) = fs::write(&out_file, &html) {
                                    eprintln!("✗ Cannot write {}: {e}", out_file.display());
                                    std::process::exit(1);
                                }
                                println!(
                                    "⚡ Built MCP App widget {} → {} in {:.2} ms ({:.1} KB single-file HTML)",
                                    file.display(),
                                    out_file.display(),
                                    t0.elapsed().as_secs_f64() * 1000.0,
                                    html.len() as f64 / 1024.0
                                );
                            }
                            Err(e) => {
                                eprintln!("✗ MCP App build failed: {e}");
                                std::process::exit(1);
                            }
                        }
                    } else {
                        match codegen::build_to_dir_with_backend(&prog, &out, &backend) {
                            Ok(st) => {
                                copy_assets_if_present(&file, &out);
                                let total = st.html_bytes + st.css_bytes + st.js_bytes + st.stage_bytes;
                                let mut webgl_parts = Vec::new();
                                if st.stage_js_bytes > 0 { webgl_parts.push(format!("stage.js: {} B", st.stage_js_bytes)); }
                                if st.mini3d_bytes > 0 { webgl_parts.push(format!("mini3d.js: {} B", st.mini3d_bytes)); }
                                if st.shader_bytes > 0 { webgl_parts.push(format!("shader.js: {} B", st.shader_bytes)); }
                                let webgl_summary = if webgl_parts.is_empty() {
                                    "stage.js: 0 B".to_string()
                                } else {
                                    webgl_parts.join(" | ")
                                };
                                println!(
                                    "⚡ Built {} → {} in {:.2} ms\n   index.html: {} B | app.css: {} B | app.js: {} B | {} ({} stage, {} mini3d, {} shader, {} page{})\n   Total uncompressed: {:.1} KB",
                                    file.display(),
                                    out.display(),
                                    t0.elapsed().as_secs_f64() * 1000.0,
                                    st.html_bytes,
                                    st.css_bytes,
                                    st.js_bytes,
                                    webgl_summary,
                                    st.stage_count,
                                    st.mini3d_count,
                                    st.shader_count,
                                    st.page_count,
                                    if st.page_count == 1 { "" } else { "s" },
                                    total as f64 / 1024.0
                                );
                            }
                            Err(e) => {
                                eprintln!("✗ Build failed: {e}");
                                std::process::exit(1);
                            }
                        }
                    }
                }
                Err(diags) => {
                    print_diags(&diags, &file, false);
                    std::process::exit(1);
                }
            }
        }
        "snap" => {
            let file = match args.get(1) {
                Some(f) => PathBuf::from(f),
                None => { usage(); std::process::exit(2); }
            };
            let mut out_png = PathBuf::from("snap.png");
            let mut width: u32 = 1280;
            let mut height: u32 = 800;
            let json = args.iter().any(|a| a == "--json");
            let mut i = 2;
            while i < args.len() {
                if (args[i] == "-o" || args[i] == "--out") && i + 1 < args.len() {
                    out_png = PathBuf::from(&args[i + 1]);
                    i += 2;
                } else if args[i] == "--width" && i + 1 < args.len() {
                    width = args[i + 1].parse().unwrap_or(1280);
                    i += 2;
                } else if args[i] == "--height" && i + 1 < args.len() {
                    height = args[i + 1].parse().unwrap_or(800);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            let (prog, diags) = match compile_source(&file) {
                Ok(r) => r,
                Err(diags) => {
                    print_diags(&diags, &file, json);
                    std::process::exit(1);
                }
            };
            if diags.iter().any(|d| d.severity == "error") {
                print_diags(&diags, &file, json);
                std::process::exit(1);
            }
            let ts_ns = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
            let tmp = env::temp_dir().join(format!("maxel_snap_{}_{ts_ns}", std::process::id()));
            let _ = fs::remove_dir_all(&tmp);
            let st = match codegen::build_to_dir(&prog, &tmp) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("✗ Snap build failed: {e}");
                    std::process::exit(1);
                }
            };
            copy_assets_if_present(&file, &tmp);
            // Serve on an ephemeral 127.0.0.1 port so fetch("assets/..."), .glb, and relative routes work identically to production.
            let stop_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let snap_url = match TcpListener::bind(("127.0.0.1", 0)) {
                Ok(listener) => {
                    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
                    let _ = listener.set_nonblocking(true);
                    let root = tmp.clone();
                    let stop = stop_flag.clone();
                    std::thread::spawn(move || {
                        let canon_root = fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
                        while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                            match listener.accept() {
                                Ok((mut stream, _)) => {
                                    let root = root.clone();
                                    let canon_root = canon_root.clone();
                                    std::thread::spawn(move || {
                                        let _ = stream.set_nonblocking(false);
                                        let _ = stream.set_nodelay(true);
                                        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
                                        let mut req_buf = Vec::with_capacity(2048);
                                        let mut chunk = [0u8; 1024];
                                        loop {
                                            match stream.read(&mut chunk) {
                                                Ok(0) => return,
                                                Ok(n) => {
                                                    req_buf.extend_from_slice(&chunk[..n]);
                                                    if req_buf.windows(4).any(|w| w == b"\r\n\r\n") || req_buf.len() >= 16384 {
                                                        break;
                                                    }
                                                }
                                                Err(_) => break,
                                            }
                                        }
                                        if req_buf.is_empty() { return; }
                                        let req = String::from_utf8_lossy(&req_buf);
                                        let path = req.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
                                        let clean = path.split('?').next().unwrap_or("/");
                                        if clean == "/favicon.ico" && !root.join("favicon.ico").is_file() {
                                            let _ = stream.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                                            let _ = stream.flush();
                                            let _ = stream.shutdown(std::net::Shutdown::Write);
                                            return;
                                        }
                                        let has_trav = clean.split('/').any(|s| s == "..") || clean.contains('\\');
                                        let rel = if has_trav {
                                            String::new()
                                        } else if clean == "/" {
                                            "index.html".to_string()
                                        } else {
                                            let t = clean.trim_start_matches('/').trim_end_matches('/');
                                            let d = root.join(t);
                                            if d.is_file() { t.to_string() } else if d.join("index.html").is_file() { format!("{t}/index.html") } else { t.to_string() }
                                        };
                                        let safe = if rel.is_empty() { None } else { fs::canonicalize(root.join(&rel)).ok().filter(|p| p.is_file() && p.starts_with(&canon_root)) };
                                        let (status, mime, body) = if let Some(target) = safe {
                                            let mime = match target.extension().and_then(|e| e.to_str()).unwrap_or("") {
                                                "html" => "text/html; charset=utf-8",
                                                "css" => "text/css; charset=utf-8",
                                                "js" => "text/javascript; charset=utf-8",
                                                "json" => "application/json; charset=utf-8",
                                                "svg" => "image/svg+xml",
                                                "png" => "image/png",
                                                "webp" => "image/webp",
                                                "jpg" | "jpeg" => "image/jpeg",
                                                "glb" => "model/gltf-binary",
                                                "gltf" => "model/gltf+json",
                                                "woff2" => "font/woff2",
                                                "xml" => "application/xml; charset=utf-8",
                                                _ => "application/octet-stream",
                                            };
                                            ("200 OK", mime, fs::read(&target).unwrap_or_default())
                                        } else {
                                            ("404 Not Found", "text/plain; charset=utf-8", b"Not Found".to_vec())
                                        };
                                        let hdr = format!("HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                                        let _ = stream.write_all(hdr.as_bytes());
                                        let _ = stream.write_all(&body);
                                        let _ = stream.flush();
                                        let _ = stream.shutdown(std::net::Shutdown::Write);
                                        let mut drain = [0u8; 64];
                                        let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(80)));
                                        let _ = stream.read(&mut drain);
                                    });
                                }
                                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                                    std::thread::sleep(std::time::Duration::from_millis(12));
                                }
                                Err(_) => break,
                            }
                        }
                    });
                    format!("http://127.0.0.1:{port}/")
                }
                Err(_) => {
                    let abs_html = fs::canonicalize(tmp.join("index.html")).unwrap_or_else(|_| tmp.join("index.html"));
                    format!("file:///{}", abs_html.to_string_lossy().trim_start_matches("\\\\?\\").replace('\\', "/").replace(' ', "%20"))
                }
            };
            let abs_png = if out_png.is_absolute() {
                out_png.clone()
            } else {
                env::current_dir().unwrap_or_default().join(&out_png)
            };
            if let Some(parent) = abs_png.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let browser_bin = find_headless_browser();
            let mut captured = false;
            let mut used_browser = String::new();
            if let Some(bin) = browser_bin {
                used_browser = bin.display().to_string();
                let status = std::process::Command::new(&bin)
                    .arg("--headless=new")
                    .arg("--no-sandbox")
                    .arg("--disable-gpu-sandbox")
                    .arg("--hide-scrollbars")
                    .arg("--virtual-time-budget=3500")
                    .arg(format!("--window-size={width},{height}"))
                    .arg(format!("--screenshot={}", abs_png.display()))
                    .arg(&snap_url)
                    .output();
                if let Ok(o) = status {
                    captured = o.status.success() && abs_png.is_file();
                }
            }
            stop_flag.store(true, std::sync::atomic::Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_millis(20));
            let _ = fs::remove_dir_all(&tmp);
            if json {
                println!(
                    "{{\"ok\":{},\"captured\":{},\"browser\":\"{}\",\"screenshot\":\"{}\",\"html_bytes\":{},\"css_bytes\":{},\"js_bytes\":{},\"stage_bytes\":{},\"warnings\":{}}}",
                    captured,
                    captured,
                    json_escape(&used_browser),
                    json_escape(&abs_png.display().to_string()),
                    st.html_bytes,
                    st.css_bytes,
                    st.js_bytes,
                    st.stage_bytes,
                    diags.iter().filter(|d| d.severity == "warning").count()
                );
            } else if captured {
                println!(
                    "📸 Snapped {} → {} ({width}x{height}, html {} B, css {} B, js {} B, stage {} B)",
                    file.display(),
                    abs_png.display(),
                    st.html_bytes,
                    st.css_bytes,
                    st.js_bytes,
                    st.stage_bytes
                );
            } else {
                eprintln!(
                    "✗ Could not capture screenshot for {} — install Chrome or Edge to use `maxel snap`.",
                    file.display()
                );
            }
            if !captured {
                std::process::exit(1);
            }
        }
        "dev" => {
            let file = match args.get(1) {
                Some(f) => PathBuf::from(f),
                None => { usage(); std::process::exit(2); }
            };
            let mut out = PathBuf::from("dist");
            let mut port: u16 = 4173;
            let mut backend = String::from("auto");
            let mut i = 2;
            while i < args.len() {
                if (args[i] == "-o" || args[i] == "--out") && i + 1 < args.len() {
                    out = PathBuf::from(&args[i + 1]);
                    i += 2;
                } else if (args[i] == "-p" || args[i] == "--port") && i + 1 < args.len() {
                    port = args[i + 1].parse().unwrap_or(4173);
                    i += 2;
                } else if args[i] == "--backend" && i + 1 < args.len() {
                    backend = args[i + 1].clone();
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if let Err(e) = serve_dev(&file, &out, port, &backend) {
                eprintln!("✗ {e}");
                std::process::exit(1);
            }
        }
        "-h" | "--help" | "help" => usage(),
        other => {
            eprintln!("Unknown command `{other}`\n");
            usage();
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_checks_showcase_example() {
        let src = include_str!("../examples/watch.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
    }

    #[test]
    fn parses_and_checks_car_showroom_v2() {
        let src = include_str!("../examples/showroom.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
    }

    #[test]
    fn parses_and_checks_ui3d_example() {
        let src = include_str!("../examples/ui3d.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_ui3d");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert_eq!(stats.stage_bytes, 0, "pure 3D UI needs zero WebGL stage bytes");
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        assert!(html.contains("data-sc-3d=\"text\""));
        assert!(html.contains("data-sc-bind=\"headline\""));
        assert!(html.contains("<table>"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parses_and_checks_studio_v5_example() {
        let src = include_str!("../examples/studio.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_studio");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert_eq!(stats.stage_bytes, 0);
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        assert!(html.contains("<select"));
        assert!(html.contains("<textarea"));
        assert!(html.contains("data-sc-bind-bool=\"turbo\""));
        assert!(html.contains("data-sc-enter=\"twist-arc\""));
        assert!(html.contains("assets/cover.svg"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parses_and_checks_sculpture_v6_example() {
        let src = include_str!("../examples/sculpture.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_sculpture");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert!(stats.stage_bytes > 0);
        let stage = fs::read_to_string(tmp.join("stage.js")).unwrap();
        assert!(stage.contains("op:\"lathe\""));
        assert!(stage.contains("mirrorX:true"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parses_and_checks_reactor_v7_example() {
        let src = include_str!("../examples/reactor.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_reactor");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir_with_backend(&prog, &tmp, "auto").unwrap();
        assert!(stats.stage_bytes > 0);
        let stage = fs::read_to_string(tmp.join("stage.js")).unwrap();
        assert!(stage.contains("radial:6"));
        assert!(stage.contains("material:\"glass\""));
        assert!(stage.contains("uFloorMode"));
        assert!(stage.contains("checkFramebufferStatus"));
        assert!(stage.contains("WEBGL2-DIRECT"));
        assert!(stage.contains("readSwatches"));
        assert!(stage.contains("fitAuto:true"));
        assert!(stage.contains("loadGlbUrl"));
        assert!(stage.contains("explode:"));
        assert!(tmp.join("maxel-embed.js").is_file());
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        assert!(html.contains("data-sc-sw-color="));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parses_and_checks_motion_timeline_example() {
        let src = include_str!("../examples/motion.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_motion");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert!(stats.stage_bytes > 0);
        let js = fs::read_to_string(tmp.join("app.js")).unwrap();
        assert!(js.contains("reactor-demo"));
        assert!(js.contains("title-wave"));
        assert!(js.contains("pingpong"));
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        assert!(html.contains("data-sc-ref=\"hero-title\""));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn rejects_part_outside_model() {
        let src = r#"
            page "/" {
                stage fullscreen {
                    part "body" (roughness: 0.2)
                }
            }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let prog = parser::Parser::new(tokens).parse_program().unwrap();
        let diags = checker::check_program(&prog);
        assert!(diags.iter().any(|d| d.rule == "part-outside-model"));
    }

    #[test]
    fn catches_unknown_state_and_theme_token() {
        let src = r#"
            theme { bg: #000 }
            page "/" {
                section hero {
                    heading "Count: {missing}" (color: theme.nope)
                }
            }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let prog = parser::Parser::new(tokens).parse_program().unwrap();
        let diags = checker::check_program(&prog);
        assert!(diags.iter().any(|d| d.rule == "unknown-state"));
        assert!(diags.iter().any(|d| d.rule == "unknown-theme-token"));
    }

    #[test]
    fn supports_app_v13_tabs_modal_toast_fetch_for_persist() {
        let src = include_str!("../examples/app.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_v13_app");
        let _ = fs::remove_dir_all(&tmp);
        let st = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert_eq!(st.stage_bytes, 0);
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let js = fs::read_to_string(tmp.join("app.js")).unwrap();
        assert!(html.contains("role=\"tablist\""));
        assert!(html.contains("role=\"dialog\""));
        assert!(html.contains("role=\"status\""));
        assert!(html.contains("data-sc-for=\"users\""));
        assert!(html.contains("data-sc-item-field=\"name\""));
        assert!(js.contains("localStorage"));
        assert!(js.contains("loadFetch(\"users\""));
        assert!(js.contains("onModalClose("));
        assert!(!js.contains("${S....}"));
        assert!(!js.contains("setText(\"el-25\", ``)"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn supports_use_bootstrap_blog_and_dashboard_v12() {
        for (src, expect_html) in [
            (include_str!("../examples/blog.maxel"), "role=\"alert\""),
            (include_str!("../examples/bootstrap.maxel"), "bootstrap@5.3.3"),
            (include_str!("../examples/dashboard.maxel"), "data-sc-chart="),
        ] {
            let tokens = lexer::tokenize(src).expect("lex ok");
            let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
            let diags = checker::check_program(&prog);
            let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
            assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
            let tmp = env::temp_dir().join("maxel_test_v12_web");
            let _ = fs::remove_dir_all(&tmp);
            let st = codegen::build_to_dir(&prog, &tmp).unwrap();
            assert_eq!(st.stage_bytes, 0, "pure 2D web sites emit zero WebGL bytes");
            assert_eq!(st.mini3d_count, 0);
            let html = fs::read_to_string(tmp.join("index.html")).unwrap();
            assert!(html.contains(expect_html), "missing `{expect_html}`");
            let _ = fs::remove_dir_all(&tmp);
        }
    }

    #[test]
    fn supports_mini3d_page_titles_analytics_and_aria() {
        let shop = include_str!("../examples/shop3d.maxel");
        let t1 = lexer::tokenize(shop).expect("lex ok");
        let p1 = parser::Parser::new(t1).parse_program().expect("parse ok");
        let d1 = checker::check_program(&p1);
        assert!(d1.iter().all(|d| d.severity != "error"), "errors: {d1:#?}");
        let tmp = env::temp_dir().join("maxel_test_v10");
        let _ = fs::remove_dir_all(&tmp);
        let st = codegen::build_to_dir(&p1, &tmp).unwrap();
        assert_eq!(st.mini3d_count, 3);
        assert!(tmp.join("mini3d.js").is_file());
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let js = fs::read_to_string(tmp.join("app.js")).unwrap();
        let embed = fs::read_to_string(tmp.join("maxel-embed.js")).unwrap();
        assert!(html.contains("mini3d.js"));
        assert!(html.contains("data-sc-mini3d=\"1\""));
        assert!(js.contains("analytics"));
        assert!(js.contains("maxel:event"));
        assert!(embed.contains("maxel-product"));
        let mini = fs::read_to_string(tmp.join("mini3d.js")).unwrap();
        assert!(mini.contains("dragMap"));
        assert!(mini.contains("mini3d_rotate"));
        let _ = fs::remove_dir_all(&tmp);

        let saas = include_str!("../examples/saas.maxel");
        let t2 = lexer::tokenize(saas).unwrap();
        let p2 = parser::Parser::new(t2).parse_program().unwrap();
        let tmp2 = env::temp_dir().join("maxel_test_v10_saas");
        let _ = fs::remove_dir_all(&tmp2);
        codegen::build_to_dir(&p2, &tmp2).unwrap();
        let idx = fs::read_to_string(tmp2.join("index.html")).unwrap();
        let priv_html = fs::read_to_string(tmp2.join("privacy/index.html")).unwrap();
        assert!(idx.contains("aria-expanded=\"true\""));
        assert!(priv_html.contains("<title>Privacy Policy — Maxel Cloud</title>"));
        let _ = fs::remove_dir_all(&tmp2);
    }

    #[test]
    fn parses_and_checks_shop3d_spatial_example() {
        let src = include_str!("../examples/shop3d.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_shop3d");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert!(stats.stage_bytes > 0);
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let css = fs::read_to_string(tmp.join("app.css")).unwrap();
        let js = fs::read_to_string(tmp.join("app.js")).unwrap();
        let stage = fs::read_to_string(tmp.join("stage.js")).unwrap();
        assert!(html.contains("data-sc-3d=\"card\""));
        assert!(html.contains("sc-exp-btn"));
        assert!(html.contains("data-sc-cell=\"1\""));
        assert!(html.contains("sc-cell-in"));
        assert!(html.contains("sc-cell-tx"));
        assert!(html.contains("data-sc-depth-slider=\"1\""));
        assert!(css.contains("--sc-depth"));
        assert!(css.contains("calc(1px * var(--sc-depth,1))"));
        assert!(css.contains("translateZ(calc(34px"));
        assert!(css.contains("scale(calc(1 - 0.10"));
        assert!(js.contains("setDepth"));
        assert!(js.contains("openExpand"));
        assert!(js.contains("trigger\":\"pointer\""));
        assert!(stage.contains("follow:\"pointer\""));
        assert!(stage.contains("follow:\"scroll\""));
        assert!(stage.contains("follow:\"timer\""));
        assert!(stage.contains("makeShapeModel"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parses_and_checks_saas_v9_example() {
        let src = include_str!("../examples/saas.maxel");
        let tokens = lexer::tokenize(src).expect("lex ok");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse ok");
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_saas");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert_eq!(stats.stage_bytes, 0);
        assert_eq!(stats.page_count, 2);
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let css = fs::read_to_string(tmp.join("app.css")).unwrap();
        assert!(html.contains("<header"));
        assert!(html.contains("<nav"));
        assert!(html.contains("<footer"));
        assert!(html.contains("<details"));
        assert!(html.contains("<form"));
        assert!(html.contains("type=\"email\""));
        assert!(html.contains("required"));
        assert!(css.contains("aspect-ratio:4/3"));
        assert!(css.contains("linear-gradient("));
        assert!(html.contains("og:title"));
        assert!(html.contains("fonts.googleapis.com"));
        assert!(html.contains("<h3"));
        assert!(tmp.join("privacy/index.html").is_file());
        assert!(tmp.join("sitemap.xml").is_file());
        let priv_html = fs::read_to_string(tmp.join("privacy/index.html")).unwrap();
        assert!(priv_html.contains("../app.css"));
        let js = fs::read_to_string(tmp.join("app.js")).unwrap();
        assert!(js.contains("setShow("));
        assert!(js.contains("onSubmit("));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn supports_comparisons_logic_and_show_bindings() {
        let src = r#"
            page "/" {
                state count = 0
                state ok = true
                section hero (justify: between, maxWidth: 1400) {
                    badge "Count: {count}" (show: count >= 2 && ok)
                    heading "Title" (level: 3)
                    link "Docs" (href: "https://example.com", target: blank, variant: button)
                    button "Inc" (on click { count += 1 })
                }
            }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let prog = parser::Parser::new(tokens).parse_program().unwrap();
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_v9_expr");
        let _ = fs::remove_dir_all(&tmp);
        codegen::build_to_dir(&prog, &tmp).unwrap();
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let css = fs::read_to_string(tmp.join("app.css")).unwrap();
        let js = fs::read_to_string(tmp.join("app.js")).unwrap();
        assert!(html.contains("<h3"));
        assert!(html.contains("target=\"_blank\" rel=\"noopener noreferrer\""));
        assert!(css.contains("justify-content:space-between"));
        assert!(css.contains("max-width:1400px"));
        assert!(js.contains("((S.count >= 2) && S.ok)"));
        assert!(js.contains("setText("));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn pure_2d_page_emits_zero_stage_bytes() {
        let src = r#"
            meta { title: "Lite" }
            theme { bg: #fff, fg: #111 }
            page "/" {
                section hero (pad: 24..48) {
                    heading "Hello" (size: 28..44)
                }
            }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let prog = parser::Parser::new(tokens).parse_program().unwrap();
        let tmp = env::temp_dir().join("maxel_test_2d");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert_eq!(stats.stage_bytes, 0);
        assert_eq!(stats.stage_count, 0);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn supports_v14_api_forms_analytics_drawer_search_sort() {
        let src = r#"
            meta { title: "Hub" }
            theme { preset: "light" }
            analytics {
              storage: true
              vitals: true
              scroll: true
              errors: true
              forms: true
              api: true
              overlay: true
            }
            page "/" {
              state query = ""
              state sort_by = "name"
              state drawer_open = false
              state sent = 0 persist
              fetch users from "assets/users.json" (limit: 4, method: "GET", headers: { "Accept": "application/json" }, timeout: 5000)
              api ping "assets/users.json" (method: "GET", retries: 1)
              section main {
                input "Search" (type: search, bind: query)
                button "Ping" (call: ping, track: "ping_btn")
                button "Stats" (analytics: open)
                for u in users (cols: 2, search: query, sort: sort_by) {
                  card { text "{u.name}" }
                }
                table (cols: ("Name", "Role"), sortable: true, search: query) {
                  tr ("Elena", "Product")
                  tr ("Alexei", "Systems")
                }
                form (action: "mock:/api/leads", method: "POST", format: "json", reset: true, state: lead, on success { sent += 1 }) {
                  input "Email" (type: email, name: "email", required: true)
                  button "Send" (type: submit)
                }
              }
              drawer "New Lead" (side: right, width: 400, show: drawer_open, on close { drawer_open = false }) {
                text "Inside drawer"
              }
            }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let prog = parser::Parser::new(tokens).parse_program().unwrap();
        let diags = checker::check_program(&prog);
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "unexpected errors: {errors:#?}");
        let tmp = env::temp_dir().join("maxel_test_v14");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).unwrap();
        assert_eq!(stats.stage_bytes, 0);
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let js = fs::read_to_string(tmp.join("app.js")).unwrap();
        assert!(html.contains("data-sc-dialog=\"drawer\""));
        assert!(html.contains("data-sc-search=\"query\""));
        assert!(html.contains("data-sc-sort=\"sort_by\""));
        assert!(html.contains("data-sc-table-sort=\"1\""));
        assert!(html.contains("data-sc-table-search=\"query\""));
        assert!(html.contains("data-sc-track=\"ping_btn\""));
        assert!(js.contains("analytics:{\"enabled\":true"));
        assert!(js.contains("openAnalytics"));
        assert!(js.contains("callApi("));
        assert!(js.contains("reloadFetch("));
        assert!(js.contains("api: apiHelper"));
        assert!(js.contains("exportCsv"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn wasm_lib_check_and_compile_inline_html() {
        let (ok, json) = maxel_core::check_source_json(r#"page "/" { heading "Hi" }"#);
        assert!(ok);
        assert!(json.contains("\"ok\":true"));
        let html = maxel_core::compile_source_html(r#"theme { preset: "light" } page "/" { heading "Hello WASM" (level: 1) }"#).unwrap();
        assert!(html.contains("<style>"));
        assert!(html.contains("<script>"));
        assert!(html.contains("Hello WASM"));
        let (ok2, json2) = maxel_core::check_source_json(r#"page "/" { heading "Hi {missing_var}" }"#);
        assert!(!ok2);
        assert!(json2.contains("\"ok\":false"));
        assert!(json2.contains("unknown-state"));
    }

    #[test]
    fn v11_security_and_bug_regressions() {
        // 1. Hyphenated state names must be rejected at compile time (breaks JS)
        let (ok_hy, json_hy) = maxel_core::check_source_json(r#"page "/" { state my-count = 0 heading "{my-count}" }"#);
        assert!(!ok_hy);
        assert!(json_hy.contains("invalid-identifier"), "got: {json_hy}");

        // 2. Full security & functional regression suite
        let src = r#"
            use "bootstrap" (integrity: "sha384-test")
            meta { title: "Sec", lang: "en" }
            theme { preset: "light" }
            page "/" {
              state cart = 0 persist
              state modal_open = false
              state drawer_open = false
              state query = ""
              fetch items from "assets/users.json" (limit: 2)
              section main {
                link "Bad" (href: "javascript:alert(1)")
                link "Missing" (href: "/404")
                input "Name" (name: "name", class: "form-control")
                form (action: "mock:/api/lead", state: checkout_api, on success { cart += 1 }) {
                  button "Submit" (type: submit)
                }
                for p in items (cols: 2, search: query) {
                  card { button "Add" (on click { cart += 1 }) }
                }
                table (mode: 3d, sortable: true, search: query, cols: ("A", "B")) {
                  tr ("1", "2")
                }
              }
              modal "Cart ({cart})" (show: modal_open) { text "Body" }
              drawer "Bag ({cart})" (show: drawer_open) { text "Items" }
            }
            page "/404" { section e { heading "404" } }
            page "/../../evil" { section x { heading "Safe" } }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let prog = parser::Parser::new(tokens).parse_program().unwrap();
        let diags = checker::check_program(&prog);
        let errs: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errs.is_empty(), "expected 0 errors, got: {errs:#?}");
        assert!(diags.iter().any(|d| d.rule == "unsafe-route"), "expected unsafe-route warning on /../../evil");

        let tmp = env::temp_dir().join("maxel_test_v11_sec");
        let _ = fs::remove_dir_all(&tmp);
        codegen::build_to_dir(&prog, &tmp).unwrap();
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let _js = fs::read_to_string(tmp.join("app.js")).unwrap();

        assert!(html.contains("integrity=\"sha384-test\""));
        assert!(!html.contains("javascript:alert"));
        assert!(html.contains("href=\"404.html\""));
        assert!(html.contains("<input class=\"form-control sc-in-field\""));
        assert!(html.contains("data-sc-click-id="));
        assert!(html.contains("data-sc-table-sort=\"1\""));
        assert!(html.contains("data-sc-table-search=\"query\""));
        assert!(html.contains("data-sc-dialog=\"modal\"") && html.contains(" hidden"));
        assert!(html.contains("<h3 data-sc-id=\""));
        let rt = fs::read_to_string(tmp.join("maxel-runtime.js")).unwrap();
        assert!(rt.contains("const persistKey = (k) => \"maxel:site:\" + k;"));
        assert!(rt.contains("clickHandlers"));
        assert!(rt.contains("dialogClosers"));
        assert!(rt.contains("escHtml("));
        assert!(rt.contains("AN_CFG.forms"));
        assert!(!tmp.join("../../evil/index.html").exists());

        // 3. compile_inline_html must escape </script>
        let inline = maxel_core::compile_source_html(r#"page "/" { text "</script><img src=x>" }"#).unwrap();
        assert!(!inline.contains("</script><img"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn v12_mcp_app_target_and_analytics_adapters() {
        let src = r#"
            meta { title: "Widget" }
            theme { preset: "light" }
            analytics {
              storage: false
              plausible: "example.com"
              umami: "site-123"
              fathom: "FATHOM1"
              posthog: "phc_demo"
            }
            page "/" {
              section main { heading "MCP Widget" (level: 1) }
            }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let prog = parser::Parser::new(tokens).parse_program().unwrap();
        let diags = checker::check_program(&prog);
        assert!(diags.is_empty(), "got: {diags:#?}");
        let html = maxel_core::compile_source_html(src).unwrap();
        assert!(html.contains("plausible.io/js/script.js"));
        assert!(html.contains("data-website-id=\"site-123\""));
        assert!(html.contains("cdn.usefathom.com/script.js"));
        assert!(html.contains("__MAXEL_POSTHOG__"));
        assert!(html.contains("mcpBridge"));
        assert!(html.contains("if (!AN_CFG.enabled) return;"));
    }

    #[test]
    fn v13_components_if_else_and_static_show_eval() {
        let src = r#"
            meta { title: "Components" }
            theme { preset: "light" }
            component StatCard(label, value, tone) {
              card (pad: 16) {
                text "{label}" (color: theme.muted)
                heading "{value}" (level: 3, color: tone)
              }
            }
            page "/" {
              state yearly = false
              state count = 0
              section main {
                StatCard (label: "MRR", value: "$148k", tone: #2563EB)
                if yearly {
                  badge "Annual Billing"
                } else {
                  badge "Monthly Billing"
                }
                alert "Non-empty" (show: count >= 1)
                alert "Zero" (show: count == 0)
              }
            }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let prog = parser::Parser::new(tokens).parse_program().unwrap();
        let diags = checker::check_program(&prog);
        assert!(diags.is_empty(), "expected 0 errors/warnings, got: {diags:#?}");
        let html = maxel_core::compile_source_html(src).unwrap();
        assert!(html.contains("MRR"));
        assert!(html.contains("$148k"));
        assert!(html.contains("#2563EB"));
        assert!(html.contains("display:contents"));
        assert!(html.contains("Annual Billing"));
        assert!(html.contains("Monthly Billing"));
        // Initial `hidden` emitted on `if yearly` (false) and `count >= 1` (false), NOT on `else` (true) or `count == 0` (true)
        assert!(html.contains("hidden><span class=\"sc-") && html.contains(">Annual Billing</span>"));
        assert!(!html.contains("hidden><span class=\"sc-") || !html.split("Monthly Billing").next().unwrap_or("").ends_with("hidden><span class=\"sc-"));
        assert!(html.contains("hidden>Non-empty</div>"));
        assert!(!html.contains("hidden>Zero</div>"));
    }

    #[test]
    fn v14_import_prose_and_xss_safe_markdown() {
        let dir = env::temp_dir().join("maxel_test_v14_import");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("parts")).unwrap();
        fs::write(
            dir.join("parts/badge_box.maxel"),
            "component NoteBox(title, body) { card (pad: 14) { heading \"{title}\" (level: 3) text \"{body}\" } }\n",
        ).unwrap();
        let entry = dir.join("app.maxel");
        fs::write(
            &entry,
            r#####"import "parts/badge_box.maxel"
meta { title: "Docs" }
theme { preset: "editorial" }
page "/" {
  section main {
    NoteBox (title: "Imported!", body: "From parts/badge_box.maxel")
    prose """
# Guide

Hello **Maxel**, *fast* and `zero-dep`! [Docs](https://meexss.github.io/maxel/) and [Bad](javascript:alert(1)).

- First item
- Second item

> Quote with <script>alert(1)</script>
"""
  }
}
"#####,
        ).unwrap();
        let (prog, diags, deps) = compile_source_with_deps(&entry).unwrap();
        assert!(diags.is_empty(), "expected 0 errors/warnings, got: {diags:#?}");
        assert!(deps.len() == 2, "expected 2 watched files, got: {}", deps.len());
        let html = codegen::compile_inline_html(&prog).unwrap();
        assert!(html.contains("Imported!"));
        assert!(html.contains("<strong>Maxel</strong>"));
        assert!(html.contains("<em>fast</em>"));
        assert!(html.contains("<code>zero-dep</code>"));
        assert!(html.contains("<li>First item</li>"));
        assert!(html.contains("<blockquote>Quote with &lt;script&gt;alert(1)&lt;/script&gt;</blockquote>"));
        assert!(!html.contains("javascript:alert"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn v15_theme_toggle_empty_state_and_prose_src() {
        let dir = env::temp_dir().join("maxel_test_v15");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("assets")).unwrap();
        fs::write(dir.join("assets/guide.md"), "# Loaded MD\n\nWith **bold** and `code`.\n").unwrap();
        let entry = dir.join("app.maxel");
        fs::write(
            &entry,
            r#"
meta { title: "v1.5 Demo" }
theme { preset: "light" }
page "/" {
  state q = ""
  fetch users from "assets/users.json" (limit: 4)
  header { theme_toggle "Theme" }
  section main {
    prose (src: "assets/guide.md")
    for u in users (cols: 2, search: q, empty: "Nothing matched.") {
      card { text "{u.name}" }
    }
  }
}
"#,
        ).unwrap();
        let (prog, diags, deps) = compile_source_with_deps(&entry).unwrap();
        assert!(diags.is_empty(), "expected 0 errors/warnings, got: {diags:#?}");
        assert!(deps.len() == 2, "expected entry + guide.md tracked for live reload");
        let html = codegen::compile_inline_html(&prog).unwrap();
        assert!(html.contains("data-sc-theme-toggle=\"1\""));
        assert!(html.contains("data-maxel-theme"));
        assert!(html.contains("data-sc-empty=\"Nothing matched.\""));
        assert!(html.contains("sc-for-skel"));
        assert!(html.contains("<h1>Loaded MD</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn v16_uv_backdrop_shader_pin_and_clean_ui() {
        let src = r##"
meta { title: "v1.6 Showcase", smooth: true }
theme { preset: "light" }
page "/" {
  state accent = "#0095E8"
  stage "backdrop" (env: light, hint: false) {
    assembly "can" (explode: 0.0) {
      shape body (op: lathe, profile: ((0.55, -0.7), (0.55, 0.7)), map: "assets/label.jpg", roughnessMap: "assets/mr.jpg", bumpMap: "assets/bump.jpg", bumpScale: 0.5)
    }
  }
  motion drift (target: "can", trigger: scroll("chapter")) {
    at 0% (rotY: 0, explode: 0)
    at 100% (rotY: 180, explode: 1)
  }
  section hero (full: true, reveal: clip-up) {
    heading "CLEAN" (mode: 3d, style: clean, glow: none)
    card (mode: 3d, expandable: false) {
      text "No expand button"
    }
    mini3d (mesh: can, material: chrome, frame: false)
    mini3d (mesh: swirl, material: gold, frame: false)
  }
  section chapter (pin: true, pinHeight: 200vh, horizontal: true) {
    shader ribbon (height: 240, alpha: true, speed: 1.2, color: accent, frag: "frag = vec4(uColor, 0.5);")
  }
}
"##;
        let tokens = lexer::tokenize(src).expect("lex v1.6");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse v1.6");
        let diags = checker::check_program(&prog);
        let errs: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errs.is_empty(), "expected 0 errors, got: {errs:#?}");
        let tmp = env::temp_dir().join("maxel_test_v16");
        let _ = fs::remove_dir_all(&tmp);
        let stats = codegen::build_to_dir(&prog, &tmp).expect("build v1.6");
        assert!(stats.stage_js_bytes > 0);
        assert!(stats.mini3d_bytes > 0);
        assert!(stats.shader_bytes > 0);
        assert_eq!(stats.stage_bytes, stats.stage_js_bytes + stats.mini3d_bytes + stats.shader_bytes);
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let css = fs::read_to_string(tmp.join("app.css")).unwrap();
        let js = fs::read_to_string(tmp.join("app.js")).unwrap();
        let stage = fs::read_to_string(tmp.join("stage.js")).unwrap();
        let mini = fs::read_to_string(tmp.join("mini3d.js")).unwrap();
        let shader = fs::read_to_string(tmp.join("shader.js")).unwrap();
        assert!(!html.contains("sc-exp-btn"), "expandable: false must omit sc-exp-btn");
        assert!(!html.contains("sc-stage-hint"), "backdrop/hint: false must omit drag/scroll hint");
        assert!(html.contains("data-sc-pin=\"1\""));
        assert!(html.contains("data-sc-horiz=\"1\""));
        assert!(html.contains("data-sc-reveal=\"clip-up\""));
        assert!(html.contains("data-sc-shader="));
        assert!(html.contains("data-sc-mesh=\"can\""));
        assert!(html.contains("data-sc-mesh=\"swirl\""));
        assert!(css.contains("max-width:none"));
        assert!(css.contains("pointer-events:none"));
        assert!(js.contains("smooth:true"));
        assert!(js.contains("activeScroll"));
        assert!(js.contains("__MAXEL_TICK__"));
        assert!(stage.contains("__MAXEL_TICK__"));
        assert!(stage.contains("midY"));
        assert!(stage.contains("cfg.floorMode === 2"));
        assert!(stage.contains("camTarget"));
        assert!(stage.contains("sRotZ"));
        assert!(stage.contains("effInst"));
        assert!(stage.contains("isFlatCap"));
        assert!(js.contains("s.top < vh * 0.95"));
        assert!(mini.contains("canvas.style.visibility = \"hidden\""));
        assert!(stage.contains("pushTubeSpiral"));
        assert!(stage.contains("pushSphere"));
        assert!(stage.contains("isCream"));
        assert!(stage.contains("lidRings"));
        assert!(stage.contains("uUseFbo"));
        assert!(stage.contains("uEnvTex"));
        assert!(stage.contains("vLocalPos"));
        assert!(stage.contains("uCreamCol"));
        assert!(stage.contains("sSpread"));
        assert!(stage.contains("isOccluded"));
        assert!(stage.contains("onlyHero"));
        assert!(stage.contains("capMapUrl"));
        assert!(stage.contains("uCapTex"));
        assert!(stage.contains("isSplash"));
        assert!(stage.contains("blob"));
        assert!(stage.contains("heroInstIdx"));
        assert!(js.contains("gapBlend"));
        assert!(js.contains("data-active-sec"));
        assert!(js.contains("data-sc-chapter"));
        assert!(css.contains("--sc-accent:"));
        assert!(!css.contains(".sc-exp-btn:hover{background:#5EEAD4"));
        assert!(stage.contains("frames.push"));
        assert!(stage.contains("litho"));
        assert!(stage.contains("paper"));
        assert!(js.contains("data-sc-reveal-at"));
        assert!(mini.contains("__MAXEL_TICK__"));
        assert!(shader.contains("__MAXEL_TICK__"));
        assert!(js.contains("domTargetCache"));
        assert!(js.contains("inIframe"));
        assert!(stage.contains("instOffsets"));
        assert!(stage.contains("envTex"));
        assert!(stage.contains("idleFloat"));
        assert!(js.contains("rebuildScrollCache"));
        assert!(js.contains("Math.exp(-10.5 * dt)"));
        assert!(stage.contains("uLoc("));
        assert!(stage.contains("EXT_texture_filter_anisotropic"));
        assert!(stage.contains("SRGB8_ALPHA8"));
        assert!(stage.contains("stageXf"));
        assert!(js.contains("\"scrollSection\":\"chapter\""));
        assert!(stage.contains("mapUrl:\"assets/label.jpg\""));
        assert!(stage.contains("roughMapUrl:\"assets/mr.jpg\""));
        assert!(stage.contains("bumpMapUrl:\"assets/bump.jpg\""));
        assert!(stage.contains("backdrop:true"));
        assert!(stage.contains("alpha:true"));
        assert!(stage.contains("envMode:1"));
        assert!(mini.contains("can: makeVao"));
        assert!(mini.contains("swirl: makeVao"));
        assert!(mini.contains("uLight"));
        assert!(shader.contains("frag = vec4(uColor, 0.5);"));
        assert!(html.contains("sc-js"));
        assert!(stage.contains("stageXf"));
        assert!(stage.contains("kLerp"));
        assert!(stage.contains("0.5 - u0"));
        assert!(stage.contains("if (!cfg.backdrop)"));
        assert!(mini.contains("anyVisible"));
        assert!(shader.contains("shVisible"));
        assert!(!shader.contains("anyVisible"));
        assert!(!shader.contains("uModel"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn v110_theme_aware_table_and_before_divider() {
        let src = r##"
meta { title: "v1.10 Table & Divider" }
theme { preset: "dark", bg: #06152B, fg: #F8FAFC, accent: #0B3E9A }
page "/" {
  section process (theme: "light", divider: diagonal, compact: true, bg: #FFF7E6, maxHeight: 860) {
    heading "Specifications" (level: 2, color: #0B3E9A)
    table (cols: ("Metric", "Value", "Note"), variant: "minimal") {
      tr ("Fat", "8,5%", "GOST 31703-2012")
      tr ("Weight", "380 г", "Tin can")
      tr ("Energy", "320 ккал", "Per 100 g")
    }
  }
  section spec3d (theme: "light", bg: #FFFFFF) {
    table (mode: 3d, cols: ("Item", "Value"), bg: #FFFDF8, color: #0F172A, radius: 14, pad: 12) {
      tr ("Sugar", "43,5%")
    }
  }
}
"##;
        let tokens = lexer::tokenize(src).expect("lex v1.10");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse v1.10");
        let diags = checker::check_program(&prog);
        let errs: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errs.is_empty(), "expected 0 errors, got: {errs:#?}");
        let tmp = env::temp_dir().join("maxel_test_v110");
        let _ = fs::remove_dir_all(&tmp);
        codegen::build_to_dir(&prog, &tmp).expect("build v1.10");
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let css = fs::read_to_string(tmp.join("app.css")).unwrap();
        assert!(html.contains("data-sc-table-variant=\"minimal\""));
        assert!(html.contains("class=\"sc-num\">8,5%</td>"));
        assert!(html.contains("class=\"sc-num\">380 г</td>"));
        assert!(html.contains("class=\"sc-num\">320 ккал</td>"));
        assert!(css.contains("tabular-nums"));
        assert!(css.contains("::before{content:'';position:absolute;left:0;right:0;top:0;height:4vw"));
        assert!(!css.contains("margin-top:-4vw"));
        assert!(css.contains("max-height:860px"));
        assert!(css.contains("--sc-accent:#0B3E9A"));
        assert!(css.contains("background:#FFFDF8;color:#0F172A"));
        assert!(!css.contains("#5EEAD4"));
        assert!(!css.contains("rgba(94,234,212"));
        assert!(!css.contains("#EAF0FA"));
        assert!(!css.contains("#0D1320"));
        assert!(!css.contains("#93A0B8"));
        // 2D minimal table has 0 sc-cell-in wrappers; only the 1 cell in spec3d table should have it
        assert_eq!(html.matches("sc-cell-in").count(), 2);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn v20_universal_polish_and_auto_theme() {
        let src = r##"
meta { title: "Maxel v2.0 Landing" }
theme { preset: "auto" }
page "/" {
  header (floating: true) {
    badge "MAXEL v2" (bg: theme.accent, color: #FFFFFF, radius: 999)
    nav (gap: 12) {
      link "Overview" (href: "#hero", size: 13)
      link "Specs" (href: "#specs", size: 13)
    }
    chapter
  }
  section hero (full: true, minHeight: 75vh, pad: 48, gap: 18, theme: "light") {
    heading "Clean web by default" (level: 1, size: 36..60, weight: 800)
    tabs (variant: "swatches") {
      tab "Ocean" (active: true, swatch: #2563EB) {
        text "Primary blue palette"
      }
      tab "Forest" (swatch: #0F766E) {
        text "Editorial green palette"
      }
    }
  }
  section specs (theme: "light", divider: wave, compact: true, bg: #F8FAFC) {
    table (cols: ("Metric", "Value"), variant: "minimal") {
      tr ("3D bundle", "0 B")
      tr ("Build time", "4 ms")
    }
  }
}
"##;
        let tokens = lexer::tokenize(src).expect("lex v2.0");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse v2.0");
        let diags = checker::check_program(&prog);
        let errs: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errs.is_empty(), "expected 0 errors, got: {errs:#?}");
        let tmp = env::temp_dir().join("maxel_test_v20");
        let _ = fs::remove_dir_all(&tmp);
        codegen::build_to_dir(&prog, &tmp).expect("build v2.0");
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let css = fs::read_to_string(tmp.join("app.css")).unwrap();
        assert!(html.contains("sc-hdr-float"));
        assert!(html.contains("data-sc-tab-variant=\"swatches\""));
        assert!(html.contains("sc-tab-dot"));
        assert!(css.contains("[data-hdr-theme=light]"));
        assert!(css.contains("prefers-color-scheme:dark"));
        assert!(css.contains("@media(max-width:720px)"));
        assert!(css.contains(":focus-visible"));
        assert!(css.contains("data:image/svg+xml"));
        assert!(!css.contains("#5EEAD4"));
        assert!(!css.contains("rgba(94,234,212"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn v21_security_and_zero_legacy_accent_in_stage() {
        let base = env::temp_dir().join("maxel_sec_base");
        let _ = fs::create_dir_all(&base);
        assert!(is_safe_relative_include("parts/cards.maxel", &base));
        assert!(is_safe_relative_include("assets/guide.md", &base));
        assert!(!is_safe_relative_include("../../etc/passwd", &base));
        assert!(!is_safe_relative_include("..\\..\\secret.txt", &base));
        assert!(!is_safe_relative_include("/etc/passwd", &base));
        assert!(!is_safe_relative_include("C:\\Windows\\win.ini", &base));
        assert!(!is_safe_relative_include("", &base));
        let _ = fs::remove_dir_all(&base);

        let src = r##"
meta { title: "Stage Clean", lang: "en" }
theme { preset: "dark" }
page "/" {
  stage (ratio: 1) {
    assembly "obj" {
      shape blob1 (op: blob, radius: 0.2, material: subsurface)
    }
  }
  card (mode: 3d) { text "Hello" }
}
"##;
        let tokens = lexer::tokenize(src).expect("lex v2.1");
        let prog = parser::Parser::new(tokens).parse_program().expect("parse v2.1");
        let tmp = env::temp_dir().join("maxel_test_v21");
        let _ = fs::remove_dir_all(&tmp);
        codegen::build_to_dir(&prog, &tmp).expect("build v2.1");
        let html = fs::read_to_string(tmp.join("index.html")).unwrap();
        let css = fs::read_to_string(tmp.join("app.css")).unwrap();
        let stage = fs::read_to_string(tmp.join("stage.js")).unwrap();
        assert!(!html.contains("Открыть почти на весь экран"));
        assert!(!css.contains("#5EEAD4"));
        assert!(!css.contains("rgba(94,234,212"));
        assert!(!stage.contains("#5EEAD4"));
        assert!(!stage.contains("0x5eead4"));
        assert!(!stage.contains("condensed-milk"));
        assert!(!stage.contains("WEBGL2+WGPU"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn v22_list_mutations_lexer_and_shared_multipage_runtime() {
        // 1. Lexer: `count-1` must split into Ident, Minus, Number while `slide-up` stays kebab-case
        let t_sub = lexer::tokenize("count-1").expect("lex count-1");
        assert!(matches!(t_sub[0].kind, lexer::TokenKind::Ident(ref s) if s == "count"));
        assert!(matches!(t_sub[1].kind, lexer::TokenKind::Minus));
        assert!(matches!(t_sub[2].kind, lexer::TokenKind::Number(n, _) if (n - 1.0).abs() < 1e-6));
        let t_kebab = lexer::tokenize("slide-up").expect("lex slide-up");
        assert!(matches!(t_kebab[0].kind, lexer::TokenKind::Ident(ref s) if s == "slide-up"));

        // 2. Real list mutations (`push`, `remove`, `pop`) compile cleanly in app.maxel
        let app_src = include_str!("../examples/app.maxel");
        let app_tokens = lexer::tokenize(app_src).expect("lex app.maxel");
        let app_prog = parser::Parser::new(app_tokens).parse_program().expect("parse app.maxel");
        let tmp_app = env::temp_dir().join("maxel_test_v22_app");
        let _ = fs::remove_dir_all(&tmp_app);
        codegen::build_to_dir(&app_prog, &tmp_app).expect("build app.maxel");
        let app_js = fs::read_to_string(tmp_app.join("app.js")).unwrap();
        assert!(app_js.contains("S.taskItems = Array.isArray(S.taskItems)"));
        assert!(app_js.contains(".slice(0, -1)"));
        assert!(app_js.contains("(S.tasks - 1)"));
        let _ = fs::remove_dir_all(&tmp_app);

        // 3. Multi-page site shares a single cached maxel-runtime.js instead of duplicating ~48 KB per route!
        let saas_src = include_str!("../examples/saas.maxel");
        let saas_tokens = lexer::tokenize(saas_src).expect("lex saas.maxel");
        let saas_prog = parser::Parser::new(saas_tokens).parse_program().expect("parse saas.maxel");
        let tmp_saas = env::temp_dir().join("maxel_test_v22_saas");
        let _ = fs::remove_dir_all(&tmp_saas);
        codegen::build_to_dir(&saas_prog, &tmp_saas).expect("build saas.maxel");
        assert!(tmp_saas.join("maxel-runtime.js").exists());
        let root_js = fs::read_to_string(tmp_saas.join("app.js")).unwrap();
        let priv_js = fs::read_to_string(tmp_saas.join("privacy/app.js")).unwrap();
        let priv_html = fs::read_to_string(tmp_saas.join("privacy/index.html")).unwrap();
        assert!(priv_html.contains("../maxel-runtime.js"));
        assert!(root_js.len() < 12_000, "expected compact root app.js, got {} B", root_js.len());
        assert!(priv_js.len() < 4_000, "expected compact privacy/app.js, got {} B", priv_js.len());
        let _ = fs::remove_dir_all(&tmp_saas);
    }
}
