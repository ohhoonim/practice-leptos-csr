use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Component, Path, PathBuf};

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("map") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

fn parse_request_path(buf: &[u8]) -> String {
    let req = String::from_utf8_lossy(buf);
    let first_line = req.lines().next().unwrap_or("");
    let raw_target = first_line.split_whitespace().nth(1).unwrap_or("/");
    let path_only = raw_target.split('?').next().unwrap_or("/");

    // 상위 디렉터리 탈출(..) 방지
    let cleaned: Vec<&str> = path_only
        .split('/')
        .filter(|seg| !seg.is_empty() && *seg != "." && *seg != "..")
        .collect();

    if cleaned.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", cleaned.join("/"))
    }
}

fn index_html(pkg_dir: &str, output_name: &str) -> String {
    let clean_pkg_dir = pkg_dir.trim_matches('/');
    format!(
        r#"<!doctype html>
<html lang="ko">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Leptos CSR Split</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module">
      import init from "/{clean_pkg_dir}/{output_name}.js";
      await init();
    </script>
  </body>
</html>"#
    )
}

fn is_pkg_asset_path(rel_path: &Path, pkg_dir: &str) -> bool {
    let first_component = rel_path.components().next();
    let expected_first = Path::new(pkg_dir.trim_matches('/')).components().next();
    matches!(
        (first_component, expected_first),
        (Some(Component::Normal(a)), Some(Component::Normal(b))) if a == b
    )
}

fn is_static_asset_ext(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("wasm" | "js" | "mjs" | "css" | "json" | "map" | "svg" | "png" | "ico")
    )
}

fn write_response(stream: &mut std::net::TcpStream, status: &str, mime: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn main() {
    let addr = std::env::var("LEPTOS_SITE_ADDR").unwrap_or_else(|_| "127.0.0.1:4000".to_string());
    let site_root = PathBuf::from(
        std::env::var("LEPTOS_SITE_ROOT").unwrap_or_else(|_| "target/site".to_string()),
    );
    let pkg_dir = std::env::var("LEPTOS_SITE_PKG_DIR").unwrap_or_else(|_| "pkg".to_string());
    let output_name = std::env::var("LEPTOS_OUTPUT_NAME").unwrap_or_else(|_| "wasm".to_string());

    let listener = TcpListener::bind(&addr).expect("failed to bind server address");
    println!(
        "Serving Leptos CSR split assets from {:?} (pkg: {pkg_dir}, entry: {output_name}.js) at http://{addr}",
        site_root
    );

    for stream in listener.incoming() {
        let Ok(mut stream) = stream else {
            continue;
        };

        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            continue;
        }

        let req_path = parse_request_path(&buf[..n]);

        if req_path == "/" {
            let html = index_html(&pkg_dir, &output_name);
            write_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
            );
            continue;
        }

        let rel = req_path.trim_start_matches('/');
        let rel_path = Path::new(rel);
        let mut file_path = site_root.join(rel_path);

        eprintln!("[server] {} -> {:?}", req_path, file_path);

        // wasm-bindgen 로더가 *_bg.wasm을 찾는데 실제 산출물이 *.wasm인 경우 보정
        if !file_path.is_file() {
            let bg_suffix = format!("{output_name}_bg.wasm");
            let main_wasm = format!("{output_name}.wasm");
            if rel.ends_with(&bg_suffix) {
                let fallback_rel = rel.replacen(&bg_suffix, &main_wasm, 1);
                let fallback_path = site_root.join(fallback_rel);
                if fallback_path.is_file() {
                    file_path = fallback_path;
                }
            }
        }

        if file_path.is_file() {
            match fs::read(&file_path) {
                Ok(bytes) => {
                    write_response(&mut stream, "200 OK", content_type(&file_path), &bytes);
                }
                Err(_) => {
                    write_response(
                        &mut stream,
                        "500 Internal Server Error",
                        "text/plain; charset=utf-8",
                        b"Read error",
                    );
                }
            }
        } else if is_pkg_asset_path(rel_path, &pkg_dir) || is_static_asset_ext(&file_path) {
            // 에셋/청크 누락 시 HTML 폴백 금지
            write_response(
                &mut stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"Asset not found",
            );
        } else {
            // HTML 라우트만 SPA 폴백
            let html = index_html(&pkg_dir, &output_name);
            write_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
            );
        }
    }
}
