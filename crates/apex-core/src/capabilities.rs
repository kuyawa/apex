use std::collections::HashSet;

use anyhow::{Result, bail};

pub const STORAGE: &str = "storage";
pub const FILES: &str = "files";
pub const CAMERA: &str = "camera";
pub const INTERNET: &str = "internet";
pub const WEBVIEW: &str = "webview";
pub const LOCAL_NETWORK: &str = "local_network";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskBand {
    Basic,
    Moderate,
    Risky,
}

impl RiskBand {
    pub fn label(self) -> &'static str {
        match self {
            Self::Basic => "BASIC",
            Self::Moderate => "MODERATE",
            Self::Risky => "RISKY",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CapabilityDefinition {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub risk: RiskBand,
    /// Every requested capability starts switched ON in a fresh review. The user can turn it off.
    pub default_granted: bool,
}

pub const CAPABILITIES: &[CapabilityDefinition] = &[
    CapabilityDefinition {
        id: STORAGE,
        title: "App storage",
        description: "Read and write its own app data.",
        risk: RiskBand::Basic,
        default_granted: true,
    },
    CapabilityDefinition {
        id: FILES,
        title: "Files you choose",
        description: "Read only files you pick with the system file picker. No folder or photo library access.",
        risk: RiskBand::Basic,
        default_granted: true,
    },
    CapabilityDefinition {
        id: LOCAL_NETWORK,
        title: "Local network",
        description: "Send and receive messages with other APEX apps on this Wi-Fi network. No internet access.",
        risk: RiskBand::Basic,
        default_granted: true,
    },
    CapabilityDefinition {
        id: INTERNET,
        title: "Internet access",
        description: "Fetch public feeds and other HTTPS content when this app asks. No access to files or local-network devices.",
        risk: RiskBand::Moderate,
        default_granted: true,
    },
    CapabilityDefinition {
        id: WEBVIEW,
        title: "In-app web pages",
        description: "Render web pages inside this app. Pages cannot call APEX actions or access app data.",
        risk: RiskBand::Moderate,
        default_granted: true,
    },
    CapabilityDefinition {
        id: CAMERA,
        title: "Camera while in use",
        description: "Use the camera only while this app is open. No microphone or photo library access.",
        risk: RiskBand::Basic,
        default_granted: true,
    },
];

pub fn definition(id: &str) -> Option<&'static CapabilityDefinition> {
    CAPABILITIES.iter().find(|capability| capability.id == id)
}

pub fn validate_manifest(permissions: &[String]) -> Result<()> {
    let mut seen = HashSet::new();
    for permission in permissions {
        if permission.trim().is_empty() {
            bail!("permission names cannot be empty");
        }
        if definition(permission).is_none() {
            bail!("unknown permission `{permission}`");
        }
        if !seen.insert(permission.as_str()) {
            bail!("duplicate permission `{permission}`");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_capability_is_switched_on_for_a_fresh_review() {
        assert!(
            CAPABILITIES
                .iter()
                .all(|capability| capability.default_granted)
        );
    }

    #[test]
    fn manifest_permissions_are_known_and_unique() {
        assert!(validate_manifest(&["storage".to_owned()]).is_ok());
        assert!(validate_manifest(&[]).is_ok());

        assert!(validate_manifest(&["camera".to_owned()]).is_ok());
        assert!(validate_manifest(&["internet".to_owned()]).is_ok());
        assert!(validate_manifest(&["webview".to_owned()]).is_ok());
        let unknown = validate_manifest(&["microphone".to_owned()]).unwrap_err();
        assert!(unknown.to_string().contains("unknown permission"));

        let duplicate =
            validate_manifest(&["storage".to_owned(), "storage".to_owned()]).unwrap_err();
        assert!(duplicate.to_string().contains("duplicate permission"));
    }
}
