use std::process::Command;

use crate::{
    application::AgentRuntime,
    domain::{AgentRuntimeId, RuntimeAvailability, RuntimeCapabilities},
};

/// Native adapter that performs the fixed, read-only Codex availability check.
pub struct CodexRuntime;

impl AgentRuntime for CodexRuntime {
    fn detect(&self) -> RuntimeAvailability {
        let output = match Command::new("codex").arg("--version").output() {
            Ok(output) => output,
            Err(_) => {
                return RuntimeAvailability::unavailable(
                    AgentRuntimeId::Codex,
                    "Codex CLI não foi encontrado. Instale ou configure o runtime para continuar.",
                );
            }
        };

        if !output.status.success() {
            return RuntimeAvailability::unavailable(
                AgentRuntimeId::Codex,
                "Codex CLI não pôde ser executado. Verifique a instalação.",
            );
        }

        let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();

        if version.is_empty() {
            return RuntimeAvailability::unavailable(
                AgentRuntimeId::Codex,
                "Codex CLI não informou uma versão compatível.",
            );
        }

        let interactive_session = supports_subcommand("app-server");
        let worker = supports_subcommand("exec");
        let capabilities = RuntimeCapabilities::detected(interactive_session, worker);

        if interactive_session && worker {
            RuntimeAvailability::degraded(
                AgentRuntimeId::Codex,
                version,
                capabilities,
                "Codex CLI detectado. Aprovação e retomada ainda não estão disponíveis no Orbit.",
            )
        } else {
            RuntimeAvailability::degraded(
                AgentRuntimeId::Codex,
                version,
                capabilities,
                "Codex CLI detectado com capacidades limitadas. Execute o diagnóstico novamente após atualizar a instalação.",
            )
        }
    }
}

fn supports_subcommand(subcommand: &str) -> bool {
    Command::new("codex")
        .args([subcommand, "--help"])
        .output()
        .is_ok_and(|output| output.status.success())
}
