use protocol::{ClientMsg, Item, ServerMsg, Action};

/// Fake backend. Later: replace the body with a connection to the real daemon.
/// The signature stays the same, so the UI doesn't change.
pub fn connect() -> (flume::Sender<ClientMsg>, flume::Receiver<ServerMsg>) {
    let (to_backend, from_ui) = flume::unbounded();
    let (to_ui, from_backend) = flume::unbounded();

    std::thread::spawn(move || {
        let titles = ["Firefox", "Terminal", "Lock Screen", "Run Backup"];
        for msg in from_ui.iter() {
            match msg {
                ClientMsg::Query { req, text } => {
                    let items = titles
                        .iter()
                        .filter(|t| t.to_lowercase().contains(&text.to_lowercase()))
                        .map(|t| Item { id: t.to_string(), title: t.to_string(),actions: vec![Action::new(t.to_string())]})
                        .collect();
                    let _ = to_ui.send(ServerMsg::Results { req, items });
                }
                ClientMsg::Activate { item_id, action_id, args } => println!("[fake backend] activate {} with {} and args {:?}",item_id,action_id,args),
            }
        }
    });

    (to_backend, from_backend)
}
