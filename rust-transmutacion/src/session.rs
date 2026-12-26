use crate::config::Parser;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
#[derive(Debug, Clone, PartialEq)] pub struct Message { pub role: String, pub content: String }
pub fn esc(s: &str) -> String { s.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t") }
impl Message { pub fn to_jsonl(&self) -> String { format!("{{\"role\":\"{}\",\"content\":\"{}\"}}", esc(&self.role), esc(&self.content)) } pub fn from_jsonl(line: &str) -> Result<Message, String> { let v = Parser::parse(line)?; Ok(Message { role: v.get("role").and_then(|r| r.as_str()).unwrap_or("user").to_string(), content: v.get("content").and_then(|c| c.as_str()).unwrap_or("").to_string() }) } }
#[derive(Debug, Clone)] pub struct Session { pub id: String, pub messages: Vec<Message> }
pub fn sessions_dir() -> PathBuf { PathBuf::from(".qwen/sessions") }
pub fn new_id() -> String { let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0); format!("{}-{}", t, std::process::id()) }
impl Session {
 pub fn new() -> Session { Session { id: new_id(), messages: Vec::new() } }
 pub fn path(&self) -> PathBuf { sessions_dir().join(format!("{}.jsonl", self.id)) }
 pub fn append(&mut self, role: &str, content: &str) -> Result<(), String> { let m = Message { role: role.into(), content: content.into() }; fs::create_dir_all(sessions_dir()).map_err(|e| e.to_string())?; let mut f = OpenOptions::new().create(true).append(true).open(self.path()).map_err(|e| e.to_string())?; writeln!(f, "{}", m.to_jsonl()).map_err(|e| e.to_string())?; self.messages.push(m); Ok(()) }
 pub fn load(id: &str) -> Result<Session, String> { let p = sessions_dir().join(format!("{}.jsonl", id)); let t = fs::read_to_string(&p).map_err(|e| format!("sesion {}: {}", id, e))?; let mut messages = Vec::new(); for line in t.lines() { if !line.trim().is_empty() { messages.push(Message::from_jsonl(line)?); } } Ok(Session { id: id.into(), messages }) }
 pub fn context_prompt(&self, prompt: &str) -> String { let mut s = String::from("Programa en Rust y C++.\n"); for m in &self.messages { s.push_str(&m.role); s.push_str(": "); s.push_str(&m.content); s.push('\n'); } s.push_str("user: "); s.push_str(prompt); s }
}
pub fn list_sessions() -> Vec<String> { let mut v = Vec::new(); if let Ok(rd) = fs::read_dir(sessions_dir()) { for e in rd.flatten() { let n = e.file_name().to_string_lossy().to_string(); if let Some(id) = n.strip_suffix(".jsonl") { v.push(id.to_string()); } } } v.sort(); v }
#[cfg(test)] mod tests { use super::*; #[test] fn jsonl_ida_y_vuelta() { let m = Message { role: "user".into(), content: "hola \"Rust\"\n".into() }; assert_eq!(Message::from_jsonl(&m.to_jsonl()).unwrap(), m); } #[test] fn contexto_solo_rust() { let mut s = Session::new(); s.messages.push(Message { role: "user".into(), content: "antes".into() }); let p = s.context_prompt("ahora"); assert!(p.contains("en Rust y C++")); assert!(p.contains("antes")); assert!(p.ends_with("ahora")); } }
pub fn branch_session(id: &str, new_id: &str) -> Result<String, String> { let src = sessions_dir().join(format!("{}.jsonl", id)); let dst = sessions_dir().join(format!("{}.jsonl", new_id)); std::fs::copy(&src, &dst).map_err(|e| e.to_string())?; Ok(new_id.to_string()) }
