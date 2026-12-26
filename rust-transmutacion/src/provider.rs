use crate::config::{Parser, Value};
use crate::session::esc;
#[derive(Clone)] pub struct Provider { pub base_url: String, pub model: String, api_key: Option<String> }
impl std::fmt::Debug for Provider { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "Provider {{ base_url: {}, model: {}, api_key: {} }}", self.base_url, self.model, if self.api_key.is_some() { "***" } else { "(sin clave)" }) } }
impl Provider {
 pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Provider { Provider { base_url: get("OPENAI_BASE_URL").unwrap_or_else(|| "http://127.0.0.1:11434/v1".into()).trim_end_matches('/').to_string(), model: get("OPENAI_MODEL").or_else(|| get("QWEN_MODEL")).unwrap_or_else(|| crate::config::DEFAULT_MODEL.into()), api_key: get("OPENAI_API_KEY").filter(|k| !k.is_empty()) } }
 pub fn load() -> Provider { Provider::from_env(|k| std::env::var(k).ok()) }
 pub fn is_local(&self) -> bool { self.base_url.contains("127.0.0.1") || self.base_url.contains("localhost") }
 pub fn chat_url(&self) -> String { format!("{}/chat/completions", self.base_url) }
 pub fn auth_header(&self) -> Option<String> { self.api_key.as_ref().map(|k| format!("Authorization: Bearer {}", k)) }
 pub fn redacted_json(&self) -> String { format!("{{\"base_url\":\"{}\",\"model\":\"{}\",\"api_key\":\"{}\",\"local\":{}}}", esc(&self.base_url), esc(&self.model), if self.api_key.is_some() { "***" } else { "" }, self.is_local()) }
 pub fn build_body(&self, prompt: &str) -> String { format!("{{\"model\":\"{}\",\"stream\":true,\"messages\":[{{\"role\":\"system\",\"content\":\"Programa SOLO en Rust.\"}},{{\"role\":\"user\",\"content\":\"{}\"}}]}}", esc(&self.model), esc(prompt)) }
}
pub fn parse_sse(line: &str) -> Option<String> { let data = line.trim().strip_prefix("data:")?.trim(); if data == "[DONE]" { return None; } let v = Parser::parse(data).ok()?; if let Some(Value::Arr(choices)) = v.get("choices") { if let Some(first) = choices.first() { return first.get("delta").and_then(|d| d.get("content")).and_then(|c| c.as_str()).map(|s| s.to_string()); } } None }
#[cfg(test)] mod tests { use super::*; #[test] fn secreto_redactado() { let p = Provider::from_env(|k| match k { "OPENAI_API_KEY" => Some("sk-secreto".into()), _ => None }); assert!(!p.redacted_json().contains("sk-secreto")); assert!(!format!("{:?}", p).contains("sk-secreto")); assert!(p.is_local()); assert_eq!(p.chat_url(), "http://127.0.0.1:11434/v1/chat/completions"); } #[test] fn sse() { assert_eq!(parse_sse("data: {\"choices\":[{\"delta\":{\"content\":\"hola\"}}]}").as_deref(), Some("hola")); assert!(parse_sse("data: [DONE]").is_none()); } }
