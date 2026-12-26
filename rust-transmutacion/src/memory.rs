use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
pub fn memory_path() -> PathBuf { PathBuf::from(".qwen/memory.md") }
pub fn load() -> String { fs::read_to_string(memory_path()).unwrap_or_default() }
pub fn remember(note: &str) -> Result<(), String> { fs::create_dir_all(".qwen").map_err(|e| e.to_string())?; let mut f = OpenOptions::new().create(true).append(true).open(memory_path()).map_err(|e| e.to_string())?; writeln!(f, "- {}", note.trim()).map_err(|e| e.to_string()) }
#[cfg(test)] mod tests { #[test] fn ruta_memoria() { assert!(super::memory_path().ends_with("memory.md")); } }
