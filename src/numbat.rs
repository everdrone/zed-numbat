use zed_extension_api::{self as zed, Command, LanguageServerId, Result, Worktree};

struct NumbatExtension;

impl zed::Extension for NumbatExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let path = worktree.which("numbat-lsp").ok_or_else(|| {
            "`numbat-lsp` not found on PATH. Install it from \
             https://github.com/irevoire/numbat (branch `lsp3`) with \
             `cargo install --path numbat-lsp`."
                .to_string()
        })?;

        Ok(Command {
            command: path,
            args: vec![],
            env: vec![],
        })
    }
}

zed::register_extension!(NumbatExtension);
