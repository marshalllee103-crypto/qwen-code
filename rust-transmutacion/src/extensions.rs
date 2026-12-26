use std::fs;
use std::path::Path;
#[derive(Debug, PartialEq)] pub struct Skill { pub name: String, pub description: String, pub body: String }
pub fn parse_skill(text: &str) -> Skill { let mut name = String::new(); let mut description = String::new(); for line in text.lines() { if let Some(v) = line.strip_prefix("name:") { name = v.trim().trim_matches('"').into(); } if let Some(v) = line.strip_prefix("description:") { description = v.trim().trim_matches('"').into(); } } Skill { name, description, body: text.to_string() } }
pub fn list_skills() -> Vec<Skill> { let mut v = Vec::new(); for base in [".qwen/skills", "rust-transmutacion/skills"] { if let Ok(rd) = fs::read_dir(base) { for e in rd.flatten() { let p = e.path().join("SKILL.md"); if let Ok(t) = fs::read_to_string(&p) { v.push(parse_skill(&t)); } } } } v }
pub fn run_hook(event: &str, tool: &str) -> String { let cmd = std::env::var(format!("QWEN_HOOK_{}", event.to_uppercase())).unwrap_or_default(); if cmd.is_empty() { return String::new(); } crate::tools::run_shell(Path::new("."), &cmd.replace("{tool}", tool)).unwrap_or_else(|e| e) }
pub fn subagent(prompt: &str) -> Result<(), String> { let id = format!("sub-{}", crate::session::new_id()); std::env::set_var("QWEN_SESSION_ID", &id); eprintln!("[subagente {}]", id); crate::agent::run(prompt) }
#[cfg(test)] mod tests { use super::*; #[test] fn skill_frontmatter() { let s = parse_skill("---\nname: rust-review\ndescription: Revisa Rust\n---\nCuerpo"); assert_eq!(s.name, "rust-review"); assert_eq!(s.description, "Revisa Rust"); } }
