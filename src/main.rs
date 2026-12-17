use ara1363::grafico::chart_svg;
use ara1363::json::parse_ingredients;
use ara1363::nucleo::{explore, demo_pantry, summary_json, Summary};
use ara1363::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1363 — Explorador de Culinária Regional (demo, 2026-12-17)",
        "es" => "ARA 1363 — Explorador de Cocina Regional (demo, 2026-12-17)",
        _ => "ARA 1363 — Regional Cuisine Explorer (demo, 2026-12-17)",
    };
    println!("{}", title);
    for m in &s.matches {
        println!("- {:<16} {:<18} score {:>5.1}  matched {}  missing {}",
            m.dish, m.region, m.score, m.matched.join("+"), m.missing.join("+"));
    }
    println!("{} dishes · {} connections · closest {}",
        s.count, s.connections.len(), s.top);
    for c in &s.connections {
        println!("  {} <-> {} via {}", c.a, c.b, c.shared.join(", "));
    }
    if !s.unknown.is_empty() {
        println!("unknown: {}", s.unknown.join(", "));
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13630").expect("bind 127.0.0.1:13630");
    println!("ARA 1363 Regional Cuisine Explorer at http://127.0.0.1:13630");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1363\",\"porta\":13630}");
        } else if first.starts_with("GET /api/demo") {
            let s = explore(&demo_pantry()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/explore") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_ingredients(body).and_then(|p| explore(&p)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1363 1.0.0"),
        "demo" => show(&explore(&demo_pantry()).unwrap(), lang),
        "explore" | "explorar" => {
            let path = args.get(1).expect("usage: ara1363 explore exemplo/ingredientes.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let pantry = parse_ingredients(&raw).expect("parse ingredients");
            show(&explore(&pantry).expect("explore"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | explore <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
