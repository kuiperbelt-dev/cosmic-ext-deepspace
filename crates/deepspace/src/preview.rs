//! Shows a file in cosmic-ext-previewer: through its D-Bus service, which
//! reuses one window, or by starting the program when there is no service.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const PROGRAM: &str = "cosmic-ext-previewer";
/// A Previewer service: bus name, object path and interface.
struct Service {
    name: &'static str,
    /// Interface names and object paths allow no dashes.
    object: &'static str,
    interface: &'static str,
}

/// Tried in this order: Previewer answers to the second until it has moved
/// to the first.
const SERVICES: [Service; 2] = [
    Service {
        name: "dev.kuiperbelt.Previewer",
        object: "/dev/kuiperbelt/Previewer",
        interface: "dev.kuiperbelt.Previewer1",
    },
    Service {
        name: "io.github.prestonbrown.cosmic-ext-previewer",
        object: "/io/github/prestonbrown/cosmic_ext_previewer",
        interface: "io.github.prestonbrown.cosmic_ext_previewer1",
    },
];
/// Starting the service takes a moment; a hung bus must not swallow the key.
const TIMEOUT: Duration = Duration::from_secs(3);

/// The error is a line for the user.
pub async fn show(path: PathBuf) -> Result<(), String> {
    let uri = crate::actions::file_uri(&path);
    match tokio::time::timeout(TIMEOUT, call_service(&uri)).await {
        Ok(Ok(())) => return Ok(()),
        Ok(Err(_)) => cosmic_ext_log::debug!("preview-fallback", "preview service failed"),
        Err(_) => cosmic_ext_log::debug!("preview-fallback", "preview service: no answer"),
    }
    start_program(&path).map_err(|_| {
        "Previews need the Previewer app (cosmic-ext-previewer), which isn't installed".into()
    })
}

async fn call_service(uri: &str) -> zbus::Result<()> {
    call_first(&zbus::Connection::session().await?, uri).await
}

/// Calls `ShowFile` on the first service that takes it.
async fn call_first(bus: &zbus::Connection, uri: &str) -> zbus::Result<()> {
    let mut result = Ok(());
    for service in &SERVICES {
        result = bus
            .call_method(
                Some(service.name),
                service.object,
                Some(service.interface),
                "ShowFile",
                &(uri, ""),
            )
            .await
            .map(drop);
        if result.is_ok() {
            break;
        }
    }
    result
}

fn start_program(path: &Path) -> std::io::Result<()> {
    let mut child = Command::new(PROGRAM)
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // Collects the exit status, so a closed preview leaves no zombie.
    std::thread::spawn(move || child.wait());
    Ok(())
}
