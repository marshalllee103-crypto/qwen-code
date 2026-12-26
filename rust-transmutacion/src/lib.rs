//! SDK esencial de Qwen Code en Rust: Rust y C++ por defecto, pesos intactos.
pub mod agent;
pub mod auth;
pub mod acp;
pub mod config;
pub mod desktop;
pub mod extensions;
pub mod mcp;
pub mod memory;
pub mod permissions;
pub mod provider;
pub mod sandbox;
pub mod tls;
pub mod team;
pub mod session;
pub mod tools;
pub mod tui;
pub mod web;
pub struct Agent { pub model: String, pub mode: permissions::Mode }
impl Agent { pub fn new() -> Agent { Agent { model: config::Settings::load().effective_model().to_string(), mode: permissions::Mode::Default } } pub fn with_mode(mut self, mode: permissions::Mode) -> Agent { self.mode = mode; self } pub fn run(&self, prompt: &str) -> Result<(), String> { std::env::set_var("QWEN_APPROVAL_MODE", format!("{:?}", self.mode).to_lowercase()); agent::run(prompt) } }
impl Default for Agent { fn default() -> Self { Agent::new() } }
