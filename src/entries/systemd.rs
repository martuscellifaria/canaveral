use super::Entry;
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

        let mut services = Vec::with_capacity(units.len());

        for (name, _description, _load, active, _sub, _following, unit_path, ..) in units {
            let unit = SystemdUnitProxy::builder(&conn)
                .path(unit_path.as_str())
                .build()
                .await?;

            let fragment_path = unit.fragment_path().await.unwrap_or_default();
            let exec = if fragment_path.is_empty() {
                format!("{terminal} -e systemctl status {name}")
            } else {
                format!("{terminal} -e {editor} {fragment_path}")
            };

            services.push(Entry {
                name,
                exec,
                comment: active,
                icon: "utilities-terminal".to_string(),
            });
        }

        services.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(services)
    })
}
