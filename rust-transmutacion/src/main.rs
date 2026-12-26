mod config;
mod desktop;
mod session;
mod tools;
mod mcp;
mod permissions;
mod tui;
mod web;
mod agent;
mod auth;
mod acp;
mod provider;
mod memory;
mod extensions;
mod sandbox;
mod tls;
mod team;
use std::env;
use std::io::{Read, Write};
use std::net::TcpStream;
fn esc(s: &str) -> String { s.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n") }
fn main() {
 let args: Vec<String> = env::args().skip(1).collect();
 if args.is_empty() || args[0] == "--help" { println!("qwen-code-rust: uso: qwen-code-rust <prompt> (modelo local {})", config::DEFAULT_MODEL); return; }
if args[0] == "--config" { println!("{}", config::Settings::load().to_json()); return; }
if args[0] == "--branch" { match session::branch_session(args.get(1).map(|s| s.as_str()).unwrap_or(""), args.get(2).map(|s| s.as_str()).unwrap_or("")) { Ok(id) => println!("{}", id), Err(e) => eprintln!("{}", e) } return; }
if args[0] == "--sessions" { for id in session::list_sessions() { println!("{}", id); } return; } if args[0] == "--resume" { match session::Session::load(args.get(1).map(|s| s.as_str()).unwrap_or("")) { Ok(s) => { for m in s.messages { println!("{}: {}", m.role, m.content); } } Err(e) => eprintln!("{}", e) } return; }
if args[0] == "--tool" { let root = std::path::Path::new("."); let r = match args.get(1).map(|s| s.as_str()) { Some("read") => tools::read_file(root, args.get(2).map(|s| s.as_str()).unwrap_or(".")), Some("ls") => tools::list_dir(root, args.get(2).map(|s| s.as_str()).unwrap_or(".")).map(|v| v.join("
")), Some("grep") => tools::grep(root, ".", args.get(2).map(|s| s.as_str()).unwrap_or("")).map(|v| v.join("
")), Some("shell") => tools::run_shell(root, &args[2..].join(" ")), _ => Err("uso: --tool read|ls|grep|shell ...".into()) }; match r { Ok(s) => println!("{}", s), Err(e) => eprintln!("{}", e) } return; }
if args[0] == "--team" { for (i, r) in team::parallel(args[1..].join(" ").split('|').map(|s| s.trim().to_string()).collect()).iter().enumerate() { println!("[{}] {}", i + 1, r); } return; } if args[0] == "--workflow" { for r in team::workflow(args[1..].join(" ").split('|').map(|s| s.trim().to_string()).collect()) { println!("{}", r); } return; } if args[0] == "--arena" { for r in team::arena(&args[1..].join(" "), 2) { println!("{}", r); } return; }
if args[0] == "--tls-test" { match tls::get_https(args.get(1).map(|s| s.as_str()).unwrap_or("")) { Ok(s) => println!("{}", s.chars().take(500).collect::<String>()), Err(e) => eprintln!("{}", e) } return; }
if args[0] == "--sandbox-ns" { match sandbox::sandbox_ns(&args[1..].join(" "), 30) { Ok(s) => println!("{}", s), Err(e) => eprintln!("{}", e) } return; }
if args[0] == "--worktree" { let r = match args.get(1).map(|s| s.as_str()) { Some("add") => sandbox::worktree_add(args.get(2).map(|s| s.as_str()).unwrap_or("")), Some("remove") => sandbox::worktree_remove(args.get(2).map(|s| s.as_str()).unwrap_or("")), _ => sandbox::worktree_list() }; match r { Ok(s) => println!("{}", s), Err(e) => eprintln!("{}", e) } return; } if args[0] == "--sandbox" { match sandbox::sandbox_run(&args[1..].join(" "), 30) { Ok(s) => println!("{}", s), Err(e) => eprintln!("{}", e) } return; }
if args[0] == "--skills" { for s in extensions::list_skills() { println!("{}: {}", s.name, s.description); } return; } if args[0] == "--subagent" { if let Err(e) = extensions::subagent(&args[1..].join(" ")) { eprintln!("{}", e); } return; }
if args[0] == "--memory" { if args.len() > 1 { let _ = memory::remember(&args[1..].join(" ")); } println!("{}", memory::load()); return; }
if args[0] == "--provider" { println!("{}", provider::Provider::load().redacted_json()); return; }
if args[0] == "--acp" { acp::serve(); return; }
if args[0] == "--auth-url" { println!("{}", auth::oauth_authorize_url(&std::env::var("QWEN_CLIENT_ID").unwrap_or_default(), "http://127.0.0.1:4170/callback", "rust")); return; }
if args[0] == "--agent" { if let Err(e) = agent::run(&args[1..].join(" ")) { eprintln!("{}", e); } return; }
if args[0] == "--desktop" { let port = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(4170); if let Err(e) = desktop::run(port) { eprintln!("{}", e); } return; }
if args[0] == "--serve" { let port = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(4170); if let Err(e) = web::serve(port) { eprintln!("{}", e); } return; }
if args[0] == "--tui" { tui::run(); return; }
if args[0] == "--permission" { let mode = permissions::Mode::parse(&std::env::var("QWEN_APPROVAL_MODE").unwrap_or_else(|_| config::Settings::load().approval_mode.unwrap_or_default())); println!("{:?}", permissions::check(&mode, &permissions::load_rules(), args.get(1).map(|s| s.as_str()).unwrap_or(""), &args[2..].join(" "))); return; }
if args[0] == "--mcp-http" { let port = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(4172); if let Err(e) = mcp::serve_http(port) { eprintln!("{}", e); } return; }
if args[0] == "--mcp-serve" { mcp::serve(); return; }
 if args[0] == "--version" { println!("qwen-code-rust {}", env!("CARGO_PKG_VERSION")); return; }
 let body = format!("{{\"model\":\"{}\",\"prompt\":\"{}\",\"stream\":false}}", config::Settings::load().effective_model(), esc(&args.join(" ")));
 let mut st = TcpStream::connect("127.0.0.1:11434").expect("Ollama no responde en 127.0.0.1:11434");
 let req = format!("POST /api/generate HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
 st.write_all(req.as_bytes()).unwrap();
 let mut raw = String::new(); st.read_to_string(&mut raw).unwrap();
 println!("{}", raw.split("\r\n\r\n").nth(1).unwrap_or(&raw));
}
#[cfg(test)] mod tests { use super::esc; #[test] fn escapa() { assert_eq!(esc("a\"b"), "a\\\"b"); } }
