use super::args::{McpArgs, McpTarget};
use super::error::{CliError, Result};
use super::output::Streams;
use std::path::PathBuf;

#[path = "../../cadcraft/src/studio_profile/publication.rs"]
mod publication;

/// No launcher consent is consulted. Only a named `--connect` endpoint can reach a window.
pub(crate) fn mcp(a: &McpArgs, io: &mut Streams<'_>) -> Result {
    if a.settings.settings_dir().is_some() {
        return Err(CliError::Usage("Aha Datum MCP does not accept a settings folder override".into()));
    }
    let backend: Box<dyn cadcraft_mcp::Backend> = match a.target() {
        McpTarget::Connect { addr, lazy, launch } => {
            if launch && env!("AHA_CLI_CHANNEL") == "nightly" {
                return Err(CliError::Usage("The Nightly CLI cannot launch the Stable control server".into()));
            }
            let remote = if lazy {
                cadcraft_mcp::Remote::lazy(&addr, launch)
            } else {
                cadcraft_mcp::Remote::connect(&addr).map_err(|source| CliError::McpConnect { addr, source })?
            };
            // Once the bridge serves: a failed start says only why it failed.
            io.errln(format_args!(
                "{}: `mcp --connect` is deprecated upstream; Aha Datum does not discover open windows automatically",
                env!("AHA_CLI_COMMAND")
            ));
            Box::new(remote)
        }
        McpTarget::Live { read_roots, write_roots, .. } | McpTarget::Headless { read_roots, write_roots } => {
            cadcraft_engine::settings_dir::set(headless_profile()?);
            headless(&read_roots, &write_roots)?
        }
    };
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    cadcraft_mcp::Server::new(backend).serve(stdin.lock(), stdout.lock())?;
    Ok(())
}

/// An explicit Aha-only override, or the same marked profile the desktop edition selected.
/// A headless run does not create a desktop profile if none exists.
fn headless_profile() -> Result<Option<PathBuf>> {
    if let Some(dir) = std::env::var_os("AHA_DATUM_CONFIG_DIR") {
        return Ok((!dir.to_str().is_some_and(|d| d.trim().is_empty())).then_some(dir.into()));
    }
    let id = if env!("AHA_CLI_CHANNEL") == "nightly" { publication::NIGHTLY } else { publication::STABLE };
    let Some(path) = publication::platform(id).filter(|p| p.exists()) else { return Ok(None) };
    publication::select(&path, id, false).map_err(|cause| CliError::Usage(cause.reason().into()))?;
    Ok(Some(path))
}

/// A headless session held to the roots given, if any.
fn headless(read_roots: &[String], write_roots: &[String]) -> Result<Box<dyn cadcraft_mcp::Backend>> {
    let roots = cadcraft_engine::file_access::AutomationRoots::with_roots(read_roots, write_roots).map_err(CliError::AutomationRoots)?;
    Ok(Box::new(cadcraft_mcp::Headless::default().with_automation_roots(roots)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{Command, parse};

    #[test]
    fn mcp_refuses_a_settings_folder_override_before_serving() {
        for target in [&[][..], &["--headless"], &["--connect", "127.0.0.1:7979"]] {
            let argv: Vec<_> = ["mcp", "--config-dir", "CADCraftData"].into_iter().chain(target.iter().copied()).map(Into::into).collect();
            let Command::Mcp(args) = parse(&argv).unwrap().command else { panic!("not MCP") };
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let result = mcp(&args, &mut Streams::new(&mut out, &mut err));
            assert!(matches!(result, Err(CliError::Usage(ref message)) if message.contains("settings folder override")));
            assert!(out.is_empty());
        }
    }
}
