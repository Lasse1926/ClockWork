use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Launcher -> daemon.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientMsg {
    Query { req: u64, text: String },
    Activate { item_id: String, action_id:String,args:HashMap<String,String> },
}

/// Daemon -> launcher.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMsg {
    Results { req: u64, items: Vec<Item> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub actions: Vec<Action>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub title: String,
    pub args: HashMap<String,String>
}

impl Action {
fn new(id:String) -> Self {
    Action { id: id.clone(), title: id.clone(), args: HashMap::new() }
}
}
