//! Le brouillon de la feuille « Renommer » : nom et icône d'un appareil.

use protocol::home::Symbol;
use protocol::wire::WireNode;

/// Brouillon en cours d'édition.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceEdit {
    pub node_id: u64,
    pub name: String,
    pub icon: Option<Symbol>,
}

impl DeviceEdit {
    pub fn from_info(info: &WireNode) -> Self {
        Self {
            node_id: info.node_id,
            name: info.custom_name.clone().unwrap_or_default(),
            icon: info.icon,
        }
    }
}
