use std::env;
use std::io::{Read, Write};
use std::net::TcpStream;
const MODEL: &str = "qwen2.5-coder:7b";
fn esc(s: &str) -> String { s.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n") }
fn main() {
 let args: Vec<String> = env::args().skip(1).collect();
 if args.is_empty() || args[0] == "--help" { println!("qwen-code-rust: uso: qwen-code-rust <prompt> (modelo local {})", MODEL); return; }
 if args[0] == "--version" { println!("qwen-code-rust {}", env!("CARGO_PKG_VERSION")); return; }
 let body = format!("{{\"model\":\"{}\",\"prompt\":\"{}\",\"stream\":false}}", MODEL, esc(&args.join(" ")));
 let mut st = TcpStream::connect("127.0.0.1:11434").expect("Ollama no responde en 127.0.0.1:11434");
 let req = format!("POST /api/generate HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
 st.write_all(req.as_bytes()).unwrap();
 let mut raw = String::new(); st.read_to_string(&mut raw).unwrap();
 println!("{}", raw.split("\r\n\r\n").nth(1).unwrap_or(&raw));
}
#[cfg(test)] mod tests { use super::esc; #[test] fn escapa() { assert_eq!(esc("a\"b"), "a\\\"b"); } }
