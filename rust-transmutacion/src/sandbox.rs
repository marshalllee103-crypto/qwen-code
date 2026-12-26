use std::path::PathBuf;
use std::process::Command;
pub fn valid_name(n: &str) -> bool { !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') }
pub fn worktree_path(name: &str) -> PathBuf { PathBuf::from(".qwen/worktrees").join(name) }
fn git(args: &[&str]) -> Result<String, String> { let o = Command::new("git").args(args).output().map_err(|e| e.to_string())?; let s = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)); if o.status.success() { Ok(s) } else { Err(s) } }
pub fn worktree_add(name: &str) -> Result<String, String> { if !valid_name(name) { return Err("nombre invalido".into()); } let p = worktree_path(name); git(&["worktree", "add", "-b", &format!("wt-{}", name), &p.to_string_lossy()]) }
pub fn worktree_list() -> Result<String, String> { git(&["worktree", "list"]) }
pub fn worktree_remove(name: &str) -> Result<String, String> { if !valid_name(name) { return Err("nombre invalido".into()); } git(&["worktree", "remove", "--force", &worktree_path(name).to_string_lossy()]) }
pub fn sandbox_run(cmd: &str, secs: u64) -> Result<String, String> { for bad in ["sudo ", "rm -rf /", "curl ", "wget ", "ssh "] { if cmd.contains(bad) { return Err(format!("sandbox bloquea: {}", bad)); } } let o = Command::new("timeout").arg(secs.to_string()).arg("env").arg("-i").arg("PATH=/usr/local/bin:/usr/bin:/bin").arg("HOME=/tmp").arg("sh").arg("-c").arg(cmd).output().map_err(|e| e.to_string())?; Ok(format!("exit={}\n{}{}", o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))) }
#[cfg(test)] mod tests { use super::*; #[test] fn nombres_y_sandbox() { assert!(valid_name("arena-1")); assert!(!valid_name("../x")); assert!(sandbox_run("echo hola", 5).unwrap().contains("hola")); assert!(sandbox_run("curl example.com", 5).is_err()); } }
