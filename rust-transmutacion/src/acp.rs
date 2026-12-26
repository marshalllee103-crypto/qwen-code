use crate::config::{Parser, Value};
use crate::mcp::value_json;
use crate::session::esc;
use std::io::{BufRead, Write};
pub trait TlsTransport { fn post_https(&self, url: &str, body: &str) -> Result<String, String>; }
pub struct SinTls; impl TlsTransport for SinTls { fn post_https(&self, _url: &str, _body: &str) -> Result<String, String> { Err("TLS remoto: interfaz segura pendiente de dependencia rustls/native-tls; no se envian secretos sin TLS".into()) } }
fn result(id: &Value, body: String) -> String { format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", value_json(id), body) }
pub fn handle(line: &str) -> Option<String> { let v = Parser::parse(line).ok()?; let id = v.get("id").cloned().unwrap_or(Value::Null); let method = v.get("method").and_then(|m| m.as_str()).unwrap_or(""); Some(match method {
 "initialize" => result(&id, "{\"protocolVersion\":1,\"agentCapabilities\":{\"loadSession\":true},\"agentInfo\":{\"name\":\"qwen-code-rust\",\"version\":\"0.1.0\"}}".into()),
 "session/new" => result(&id, format!("{{\"sessionId\":\"{}\"}}", crate::session::new_id())),
 "session/prompt" => { let prompt = v.get("params").and_then(|p| p.get("prompt")).and_then(|p| p.as_str()).unwrap_or("").to_string(); match crate::web::ollama(&prompt) { Ok(r) => result(&id, format!("{{\"stopReason\":\"end_turn\",\"content\":\"{}\"}}", esc(&r))), Err(e) => result(&id, format!("{{\"stopReason\":\"error\",\"content\":\"{}\"}}", esc(&e))) } }
 "session/cancel" => result(&id, "{}".into()),
 _ => result(&id, "{}".into()) }) }
pub fn serve() { let stdin = std::io::stdin(); let mut out = std::io::stdout(); for line in stdin.lock().lines() { if let Ok(l) = line { if let Some(r) = handle(&l) { let _ = writeln!(out, "{}", r); let _ = out.flush(); } } } }
#[cfg(test)] mod tests { use super::*; #[test] fn acp_initialize() { assert!(handle("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\"}").unwrap().contains("qwen-code-rust")); assert!(SinTls.post_https("https://x", "").is_err()); } }
