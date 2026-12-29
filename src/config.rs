use std::path::PathBuf;

use anyhow::Result;
use directories::ProjectDirs;

#[derive(Debug, Clone)]
pub struct Config {
    // Read only by the auth feature's session_path(); the public
    // (--no-default-features) build still creates the directory on load.
    #[cfg_attr(not(feature = "auth"), allow(dead_code))]
    pub data_dir: PathBuf,
    pub bustime_api_key: Option<String>,
    pub firms_map_key: Option<String>,
    pub airnow_api_key: Option<String>,
    pub ebird_api_key: Option<String>,
    pub nps_api_key: Option<String>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let data_dir = ProjectDirs::from("edu", "ucsc", "slug-mcp")
            .map(|p| p.data_dir().to_path_buf())
            .unwrap_or_else(|| dirs_fallback().unwrap_or_else(|| PathBuf::from(".slug-mcp")));

        std::fs::create_dir_all(&data_dir)?;

        Ok(Self {
            data_dir,
            bustime_api_key: api_key("SLUG_MCP_BUSTIME_KEY"),
            firms_map_key: api_key("SLUG_MCP_FIRMS_KEY"),
            airnow_api_key: api_key("AIRNOW_API_KEY"),
            ebird_api_key: api_key("EBIRD_API_KEY"),
            nps_api_key: api_key("NPS_API_KEY"),
        })
    }

    #[cfg(feature = "auth")]
    pub fn session_path(&self) -> PathBuf {
        self.data_dir.join("session.enc")
    }
}

/// An unset GitHub Actions secret arrives as an empty variable, not a missing one.
fn api_key(var: &str) -> Option<String> {
    non_blank(std::env::var(var).ok())
}

fn non_blank(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

fn dirs_fallback() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".slug-mcp"))
}

mod dirs {
    use std::path::PathBuf;
    pub fn home_dir() -> Option<PathBuf> {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

#[cfg(test)]
mod tests {
    use super::non_blank;

    #[test]
    fn blank_keys_count_as_unset() {
        assert_eq!(non_blank(None), None);
        assert_eq!(non_blank(Some(String::new())), None);
        assert_eq!(non_blank(Some("  ".into())), None);
        assert_eq!(non_blank(Some("k".into())).as_deref(), Some("k"));
    }
}
