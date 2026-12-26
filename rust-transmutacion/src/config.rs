use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
#[derive(Debug, Clone, PartialEq)] pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(BTreeMap<String, Value>) }
impl Value { pub fn get(&self, k: &str) -> Option<&Value> { if let Value::Obj(m) = self { m.get(k) } else { None } } pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } } pub fn as_i64(&self) -> Option<i64> { if let Value::Num(n) = self { Some(*n as i64) } else { None } } }
pub struct Parser { cs: Vec<char>, i: usize }
impl Parser {
 pub fn parse(s: &str) -> Result<Value, String> { let mut p = Parser { cs: s.chars().collect(), i: 0 }; let v = p.value()?; p.ws(); if p.i == p.cs.len() { Ok(v) } else { Err(format!("JSON: sobra texto en {}", p.i)) } }
 fn ws(&mut self) { while self.i < self.cs.len() && self.cs[self.i].is_whitespace() { self.i += 1; } }
 fn peek(&mut self) -> Result<char, String> { self.ws(); self.cs.get(self.i).copied().ok_or_else(|| "JSON: fin inesperado".to_string()) }
 fn value(&mut self) -> Result<Value, String> { match self.peek()? { '{' => self.obj(), '[' => self.arr(), '"' => Ok(Value::Str(self.string()?)), 't' => self.lit("true", Value::Bool(true)), 'f' => self.lit("false", Value::Bool(false)), 'n' => self.lit("null", Value::Null), _ => self.num() } }
 fn lit(&mut self, w: &str, v: Value) -> Result<Value, String> { for c in w.chars() { if self.cs.get(self.i) != Some(&c) { return Err("JSON: literal invalido".into()); } self.i += 1; } Ok(v) }
 fn num(&mut self) -> Result<Value, String> { let s = self.i; while self.i < self.cs.len() && "-+0123456789.eE".contains(self.cs[self.i]) { self.i += 1; } let t: String = self.cs[s..self.i].iter().collect(); t.parse::<f64>().map(Value::Num).map_err(|_| "JSON: numero invalido".to_string()) }
 fn string(&mut self) -> Result<String, String> { self.ws(); self.i += 1; let mut out = String::new(); loop { let c = *self.cs.get(self.i).ok_or("JSON: cadena sin cerrar")?; self.i += 1; match c { '"' => return Ok(out), '\\' => { let e = *self.cs.get(self.i).ok_or("JSON: escape incompleto")?; self.i += 1; match e { 'n' => out.push('\n'), 't' => out.push('\t'), 'r' => out.push('\r'), 'u' => { let h: String = self.cs[self.i..self.i+4].iter().collect(); self.i += 4; out.push(char::from_u32(u32::from_str_radix(&h, 16).map_err(|_| "JSON: \\u invalido")?).ok_or("JSON: \\u invalido")?); } other => out.push(other) } } _ => out.push(c) } } }
 fn obj(&mut self) -> Result<Value, String> { self.i += 1; let mut m = BTreeMap::new(); if self.peek()? == '}' { self.i += 1; return Ok(Value::Obj(m)); } loop { let k = self.string()?; if self.peek()? != ':' { return Err("JSON: se esperaba :".into()); } self.i += 1; let v = self.value()?; m.insert(k, v); match self.peek()? { ',' => { self.i += 1; } '}' => { self.i += 1; return Ok(Value::Obj(m)); } _ => return Err("JSON: se esperaba , o }".into()) } } }
 fn arr(&mut self) -> Result<Value, String> { self.i += 1; let mut a = Vec::new(); if self.peek()? == ']' { self.i += 1; return Ok(Value::Arr(a)); } loop { a.push(self.value()?); match self.peek()? { ',' => { self.i += 1; } ']' => { self.i += 1; return Ok(Value::Arr(a)); } _ => return Err("JSON: se esperaba , o ]".into()) } } }
}
pub const DEFAULT_MODEL: &str = "qwen2.5-coder:7b";
pub const DEFAULT_LANGUAGE: &str = "rust"; // Regla de Franco: solo Rust por mientras.
#[derive(Debug, Clone, PartialEq)] pub struct Settings { pub model: Option<String>, pub theme: Option<String>, pub approval_mode: Option<String>, pub max_session_turns: Option<i64>, pub temperature: Option<f64>, pub context_file: Option<String> }
impl Default for Settings { fn default() -> Self { Settings { model: None, theme: None, approval_mode: None, max_session_turns: None, temperature: None, context_file: None } } }
impl Settings {
 pub fn from_value(v: &Value) -> Settings { let model = v.get("model").and_then(|m| m.as_str().map(|s| s.to_string()).or_else(|| m.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))); Settings { model, theme: v.get("ui").and_then(|u| u.get("theme")).and_then(|t| t.as_str()).map(|s| s.to_string()), approval_mode: v.get("general").and_then(|g| g.get("approvalMode")).or_else(|| v.get("approvalMode")).and_then(|t| t.as_str()).map(|s| s.to_string()), max_session_turns: v.get("model").and_then(|m| m.get("maxSessionTurns")).and_then(|t| t.as_i64()), temperature: match v.get("model").and_then(|m| m.get("temperature")) { Some(crate::config::Value::Num(n)) => Some(*n), _ => None }, context_file: v.get("context").and_then(|c| c.get("fileName")).and_then(|t| t.as_str()).map(|s| s.to_string()) } }
 pub fn merge(&mut self, o: Settings) { if o.model.is_some() { self.model = o.model; } if o.theme.is_some() { self.theme = o.theme; } if o.approval_mode.is_some() { self.approval_mode = o.approval_mode; } if o.max_session_turns.is_some() { self.max_session_turns = o.max_session_turns; } if o.temperature.is_some() { self.temperature = o.temperature; } if o.context_file.is_some() { self.context_file = o.context_file; } }
 pub fn apply_env(&mut self, get: impl Fn(&str) -> Option<String>) { if let Some(m) = get("QWEN_MODEL").or_else(|| get("OPENAI_MODEL")) { if !m.is_empty() { self.model = Some(m); } } }
 pub fn effective_model(&self) -> &str { self.model.as_deref().unwrap_or(DEFAULT_MODEL) }
 pub fn language(&self) -> &str { DEFAULT_LANGUAGE }
 pub fn to_json(&self) -> String { format!("{{\"model\":{{\"name\":\"{}\"}},\"ui\":{{\"theme\":{}}},\"general\":{{\"approvalMode\":{}}},\"language\":\"{}\"}}", self.effective_model(), opt(&self.theme), opt(&self.approval_mode), self.language()) }
 pub fn load() -> Settings { let mut s = Settings::default(); for p in settings_paths() { if let Ok(t) = fs::read_to_string(&p) { if let Ok(v) = Parser::parse(&t) { s.merge(Settings::from_value(&v)); } } } s.apply_env(|k| std::env::var(k).ok()); s }
}
fn opt(o: &Option<String>) -> String { match o { Some(s) => format!("\"{}\"", s), None => "null".into() } }
pub fn settings_paths() -> Vec<PathBuf> { let mut v = Vec::new(); if let Ok(h) = std::env::var("HOME") { v.push(PathBuf::from(h).join(".qwen/settings.json")); } v.push(PathBuf::from(".qwen/settings.json")); v }
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn parsea_settings_esencial() { let v = Parser::parse("{\"model\":{\"name\":\"qwen2.5-coder:7b\",\"maxSessionTurns\":50},\"ui\":{\"theme\":\"dark\"},\"general\":{\"approvalMode\":\"default\"}}").unwrap(); let s = Settings::from_value(&v); assert_eq!(s.effective_model(), "qwen2.5-coder:7b"); assert_eq!(s.theme.as_deref(), Some("dark")); assert_eq!(s.max_session_turns, Some(50)); }
 #[test] fn workspace_gana_a_usuario_y_env_gana_a_todo() { let mut s = Settings::from_value(&Parser::parse("{\"model\":{\"name\":\"a\"}}").unwrap()); s.merge(Settings::from_value(&Parser::parse("{\"model\":{\"name\":\"b\"}}").unwrap())); assert_eq!(s.effective_model(), "b"); s.apply_env(|k| if k == "OPENAI_MODEL" { Some("c".into()) } else { None }); assert_eq!(s.effective_model(), "c"); }
 #[test] fn por_defecto_solo_rust() { let s = Settings::default(); assert_eq!(s.language(), "rust"); assert!(s.to_json().contains("\"language\":\"rust\"")); }
 #[test] fn json_invalido_es_error() { assert!(Parser::parse("{no").is_err()); }
}
