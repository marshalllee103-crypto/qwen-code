use qwen_code_rust::{config::Settings, permissions::Mode, Agent};
fn main() { println!("config: {}", Settings::load().to_json()); let agent = Agent::new().with_mode(Mode::Default); println!("modelo SDK: {}", agent.model); if let Some(prompt) = std::env::args().nth(1) { agent.run(&prompt).expect("agente"); } }
