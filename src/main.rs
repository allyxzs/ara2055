//! CLI + local server for ARA 2055: demo | compare <items.json> | grafico [out.svg] | serve | --version.
use ara2055::grafico::chart_svg;
use ara2055::json::{parse_items, summary_json};
use ara2055::nucleo::{analyze, demo, report, AGENTE, PORTA, VERSAO};
use ara2055::web::PAGINA;
use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let mut lang = "en";
    let mut as_json = false;
    let mut rest: Vec<String> = Vec::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--lang" if i + 1 < args.len() => {
                lang = Box::leak(args[i + 1].clone().into_boxed_str());
                i += 2;
            }
            "--json" => {
                as_json = true;
                i += 1;
            }
            other => {
                rest.push(other.to_string());
                i += 1;
            }
        }
    }
    match cmd {
        "--version" | "version" => println!("ara2055 {}", VERSAO),
        "demo" => print_summary(&demo(), lang, as_json),
        "compare" => {
            let Some(path) = rest.first() else {
                eprintln!("usage: ara2055 compare exemplo/items.json");
                std::process::exit(2);
            };
            let data = std::fs::read_to_string(path).unwrap_or_else(|e| fatal(&e.to_string()));
            let items = parse_items(&data).unwrap_or_else(|e| fatal(&e));
            let s = analyze(&items).unwrap_or_else(|e| fatal(&e));
            print_summary(&s, lang, as_json);
        }
        "grafico" => {
            let out = rest.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).unwrap_or_else(|e| fatal(&e.to_string()));
            println!("wrote {}", out);
        }
        "serve" => serve(),
        other => {
            eprintln!("unknown command: {}\nusage: ara2055 demo|compare|grafico|serve|--version", other);
            std::process::exit(2);
        }
    }
}

fn fatal(msg: &str) -> ! {
    eprintln!("error: {}", msg);
    std::process::exit(1);
}

fn print_summary(s: &ara2055::nucleo::Summary, lang: &str, as_json: bool) {
    if as_json {
        println!("{}", summary_json(s));
    } else {
        println!("{}", report(s, lang));
    }
}

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let addr = format!("127.0.0.1:{}", PORTA);
    let listener = TcpListener::bind(&addr).unwrap_or_else(|e| fatal(&e.to_string()));
    println!("ARA 2055 at http://{} (Ctrl+C to stop)", addr);
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let read = stream.read(&mut buf).unwrap_or(0);
            if read == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..read]);
            let text = String::from_utf8_lossy(&raw).to_string();
            if let Some(pos) = text.find("\r\n\r\n") {
                let head = text[..pos].to_lowercase();
                let want: usize = head
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:"))
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        let mut parts = first.split_whitespace();
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
            ("GET", "/api/health") => respond(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                &format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENTE, PORTA),
            ),
            ("GET", "/api/demo") => {
                let body = summary_json(&demo());
                respond(&mut stream, 200, "application/json; charset=utf-8", &body);
            }
            ("POST", "/api/compare") => {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                match parse_items(body).and_then(|items| analyze(&items)) {
                    Ok(s) => {
                        let json = summary_json(&s);
                        respond(&mut stream, 200, "application/json; charset=utf-8", &json);
                    }
                    Err(e) => respond(
                        &mut stream,
                        400,
                        "application/json; charset=utf-8",
                        &format!("{{\"error\":\"{}\"}}", e.replace('"', "'")),
                    ),
                }
            }
            _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
        }
    }
}
