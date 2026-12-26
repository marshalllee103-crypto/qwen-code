use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
pub fn memory_path() -> PathBuf { PathBuf::from(".qwen/memory.md") }
pub fn load() -> String { fs::read_to_string(memory_path()).unwrap_or_default() }
pub fn remember(note: &str) -> Result<(), String> { fs::create_dir_all(".qwen").map_err(|e| e.to_string())?; let mut f = OpenOptions::new().create(true).append(true).open(memory_path()).map_err(|e| e.to_string())?; writeln!(f, "- {}", note.trim()).map_err(|e| e.to_string()) }
#[cfg(test)] mod tests { #[test] fn ruta_memoria() { assert!(super::memory_path().ends_with("memory.md")); } }
pub fn auto_remember(text: &str) -> Vec<String> { let mut facts = Vec::new(); for line in text.lines() { let l = line.trim(); if l.contains("recuerda") || l.contains("se llama") || l.contains("codigo secreto") || l.contains("prefiere") { facts.push(l.to_string()); let _ = remember(l); } } facts }
pub fn compress(messages: &[crate::session::Message], keep: usize) -> String { if messages.len() <= keep { return messages.iter().map(|m| format!("{}: {}", m.role, m.content)).collect::<Vec<_>>().join("\n"); } let old = &messages[..messages.len()-keep]; let recent = &messages[messages.len()-keep..]; format!("Resumen de {} mensajes: {}\nReciente:\n{}", old.len(), old.iter().map(|m| m.content.chars().take(60).collect::<String>()).collect::<Vec<_>>().join(" | "), recent.iter().map(|m| format!("{}: {}", m.role, m.content)).collect::<Vec<_>>().join("\n")) }
#[cfg(test)] mod tests_auto { use super::*; #[test] fn comprime() { let msgs: Vec<_> = (0..10).map(|i| crate::session::Message { role: "user".into(), content: format!("m{}", i) }).collect(); let c = compress(&msgs, 2); assert!(c.contains("Resumen de 8")); assert!(c.contains("m9")); } }
