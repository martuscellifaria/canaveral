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

pub fn fetch_services(terminal: &str, editor: &str) -> Result<Vec<Entry>> {
    let mut services: Vec<Entry> = vec![];
    block_on(async {
        let conn = Connection::system().await?;
        let manager = SystemdManagerProxy::new(&conn).await?;
        let units = manager.list_units_by_patterns(&[], &["*.service"]).await?;
        for (name, description, _load, active, sub, ..) in units {
            let service_name = name.clone();
            match active.as_str() {
                "active" => {
                    services.push(Entry {
                        name: name,
                        exec: format!("{} -e {} {}", terminal, editor, service_name),
                        comment: "active".to_string(),
                        icon: "utilities-terminal".to_string(),
                    });
                    // println!("{name:<40} \u{1F534}")
                }
                "inactive" | "deactivating" => {
                    services.push(Entry {
                        name: name,
                        exec: format!("{} -e {} {}", terminal, editor, service_name),
                        comment: "inactive".to_string(),
                        icon: "utilities-terminal".to_string(),
                    });
                    // println!("{name:<40} \u{1F7E2}")
                }
                "failed" => {
                    services.push(Entry {
                        name: name,
                        exec: format!("{} -e {} {}", terminal, editor, service_name),
                        comment: "failed".to_string(),
                        icon: "utilities-terminal".to_string(),
                    });
                    // println!("{name:<40} \u{1F7E1}")
                }
                _ => {
                    services.push(Entry {
                        name: name,
                        exec: format!("{} -e {} {}", terminal, editor, service_name),
                        comment: "active".to_string(),
                        icon: "utilities-terminal".to_string(),
                    });
                    // println!("{name:<40} \u{26AA}")
                }
            };
        }
        Ok(services)
    })
}
