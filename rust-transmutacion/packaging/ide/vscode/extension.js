const vscode = require("vscode");
const { spawn } = require("child_process");
function activate(ctx) {
  ctx.subscriptions.push(vscode.commands.registerCommand("qwenCodeRust.open", () => {
    const term = vscode.window.createTerminal("Qwen Code Rust ACP");
    term.show(); term.sendText("qwen-code-rust --acp");
  }));
}
module.exports = { activate };
