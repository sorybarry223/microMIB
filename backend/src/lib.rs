//! microMIB: Axum HTTP service wrapping `snmptranslate` and `snmpwalk`.
//!
//! SNMP work runs in `tokio::task::spawn_blocking` so the async runtime is not blocked.

pub mod app;
pub mod snmp;
pub mod tree;

pub use app::app_router;
pub use tree::{parse_line, parse_tree, MibNode, count_nodes};
