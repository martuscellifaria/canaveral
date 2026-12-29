use super::Entry;
use futures_util::future::join_all;
use zbus::{Connection, OwnedObjectPath, Result, block_on, proxy};

#[proxy(
    interface = "org.freedesktop.systemd1.Manager",
    default_service = "org.freedesktop.systemd1",
    default_path = "/org/freedesktop/systemd1"
)]
trait SystemdManager {
    fn list_units_by_patterns(
        &self,
        states: &[&str],
        patterns: &[&str],
    ) -> Result<
        Vec<(
            String,
            String,
            String,
            String,
            String,
            String,
            OwnedObjectPath,
            u32,
            String,
            OwnedObjectPath,
        )>,
    >;
}

#[proxy(
    interface = "org.freedesktop.systemd1.Unit",
    default_service = "org.freedesktop.systemd1"
)]
trait SystemdUnit {
    #[zbus(property)]
    fn fragment_path(&self) -> Result<String>;

    #[zbus(property)]
    fn active_state(&self) -> Result<String>;
}

pub fn fetch_services(terminal: &str, editor: &str) -> Result<Vec<Entry>> {
    block_on(async {
        let conn = Connection::system().await?;
        let manager = SystemdManagerProxy::new(&conn).await?;
        let units = manager.list_units_by_patterns(&[], &["*.service"]).await?;

        let futures = units.into_iter().map(
            |(name, _desc, _load, active, _sub, _follow, unit_path, ..)| {
                let conn = conn.clone();
                let terminal = terminal.to_string();
                let editor = editor.to_string();
                async move {
                    let fragment_path = match guess_fragment_path(&name) {
                        Some(p) => p,
                        None => {
                            let unit = SystemdUnitProxy::builder(&conn)
                                .path(unit_path.as_str())
                                .build()
                                .await?;
                            unit.fragment_path().await.unwrap_or_default()
                        }
                    };
                    let exec = if fragment_path.is_empty() {
                        format!("{terminal} -e systemctl status {name}")
                    } else {
                        format!("{terminal} -e {editor} {fragment_path}")
                    };
                    Ok::<_, zbus::Error>(Entry {
                        name,
                        exec,
                        comment: active,
                        icon: "utilities-terminal".to_string(),
                    })
                }
            },
        );

        let mut services: Vec<Entry> =
            join_all(futures).await.into_iter().collect::<Result<_>>()?;
        services.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(services)
    })
}

fn guess_fragment_path(name: &str) -> Option<String> {
    for dir in [
        "/etc/systemd/system",
        "/run/systemd/system",
        "/usr/lib/systemd/system",
    ] {
        let p = format!("{dir}/{name}");
        if std::path::Path::new(&p).exists() {
            return Some(p);
        }
    }
    None
}
