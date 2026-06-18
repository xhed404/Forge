#[derive(Debug, Clone, Default)]
pub struct LspServer;

impl LspServer {
    pub fn run(&self) -> &'static str {
        "forge-lsp-ready"
    }
}
