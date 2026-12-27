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
        Ok(Err(_)) => say!("{} preview service failed", crate::app::clock()),
        Err(_) => say!("{} preview service: no answer", crate::app::clock()),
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::net::UnixStream;

    type Calls = Arc<Mutex<Vec<String>>>;
    struct New(Calls);
    struct Old(Calls);

    /// Served always: a connection with nothing to serve never answers.
    struct Other;

    #[zbus::interface(name = "org.example.Other")]
    impl Other {
        fn nothing(&self) {}
    }

    #[zbus::interface(name = "dev.kuiperbelt.Previewer1")]
    impl New {
        fn show_file(&self, uri: String, _parent: String) {
            self.0.lock().unwrap().push(format!("new {uri}"));
        }
    }

    #[zbus::interface(name = "io.github.prestonbrown.cosmic_ext_previewer1")]
    impl Old {
        fn show_file(&self, uri: String, _parent: String) {
            self.0.lock().unwrap().push(format!("old {uri}"));
        }
    }

    /// The calls a Previewer gets that serves the new name, the old one or
    /// both, over a private socket pair: no bus is needed.
    fn calls(new: bool, old: bool) -> (bool, Vec<String>) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let calls = Calls::default();
            let (a, b) = UnixStream::pair().unwrap();
            let mut server = zbus::connection::Builder::unix_stream(a)
                .server(zbus::Guid::generate())
                .unwrap()
                .p2p()
                .serve_at("/other", Other)
                .unwrap();
            if new {
                let path = "/dev/kuiperbelt/Previewer";
                server = server.serve_at(path, New(calls.clone())).unwrap();
            }
            if old {
                let path = "/io/github/prestonbrown/cosmic_ext_previewer";
                server = server.serve_at(path, Old(calls.clone())).unwrap();
            }
            let client = zbus::connection::Builder::unix_stream(b).p2p();
            let (_server, client) = tokio::try_join!(server.build(), client.build()).unwrap();
            let ok = call_first(&client, "file:///made/up").await.is_ok();
            let calls = calls.lock().unwrap().clone();
            (ok, calls)
        })
    }

    #[test]
    fn previewer_is_called_by_its_new_name_first() {
        assert_eq!(
            calls(true, true),
            (true, vec!["new file:///made/up".into()])
        );
    }

    #[test]
    fn a_previewer_with_the_old_name_still_answers() {
        assert_eq!(
            calls(false, true),
            (true, vec!["old file:///made/up".into()])
        );
    }

    #[test]
    fn no_previewer_is_an_error() {
        assert_eq!(calls(false, false), (false, vec![]));
    }
}
