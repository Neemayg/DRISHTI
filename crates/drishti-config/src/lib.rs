use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ConfigError {
    #[error("Failed to read configuration file '{0}': {1}")]
    FileReadError(String, String),
    #[error("Failed to parse TOML configuration file '{0}': {1}")]
    ParseError(String, String),
    #[error("Invalid configuration value for field '{0}': {1}")]
    InvalidValue(String, String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConfigSource {
    Default,
    ConfigFile(String),
    Environment,
    CliOverride,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DrishtiFileConfig {
    pub python_path: Option<String>,
    pub script_path: Option<String>,
    pub model_dir: Option<String>,
    pub output_format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolvedConfig {
    pub python_path: String,
    pub script_path: String,
    pub model_dir: String,
    pub output_format: String,
    pub python_path_source: ConfigSource,
    pub script_path_source: ConfigSource,
    pub model_dir_source: ConfigSource,
    pub output_format_source: ConfigSource,
}

impl Default for ResolvedConfig {
    fn default() -> Self {
        Self {
            python_path: "python3".to_string(),
            script_path: "ML/data_pipeline/inference.py".to_string(),
            model_dir: "ML/data_pipeline/models".to_string(),
            output_format: "pretty".to_string(),
            python_path_source: ConfigSource::Default,
            script_path_source: ConfigSource::Default,
            model_dir_source: ConfigSource::Default,
            output_format_source: ConfigSource::Default,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ConfigOverride {
    pub python_path: Option<String>,
    pub script_path: Option<String>,
    pub model_dir: Option<String>,
    pub output_format: Option<String>,
}

pub fn resolve_config(overrides: ConfigOverride) -> Result<ResolvedConfig, ConfigError> {
    let mut config = ResolvedConfig::default();

    // 1. Check for drishti.toml in current dir or workspace root
    let config_file_path = env::var("DRISHTI_CONFIG_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let candidates = [
                PathBuf::from("drishti.toml"),
                PathBuf::from("../drishti.toml"),
                PathBuf::from("../../drishti.toml"),
            ];
            candidates
                .into_iter()
                .find(|p| p.exists())
                .unwrap_or_else(|| PathBuf::from("drishti.toml"))
        });

    if config_file_path.exists() {
        let content = fs::read_to_string(&config_file_path).map_err(|e| {
            ConfigError::FileReadError(config_file_path.display().to_string(), e.to_string())
        })?;

        let file_cfg: DrishtiFileConfig = toml::from_str(&content).map_err(|e| {
            ConfigError::ParseError(config_file_path.display().to_string(), e.to_string())
        })?;

        let src_name = config_file_path.display().to_string();

        if let Some(p) = file_cfg.python_path {
            config.python_path = p;
            config.python_path_source = ConfigSource::ConfigFile(src_name.clone());
        }
        if let Some(s) = file_cfg.script_path {
            config.script_path = s;
            config.script_path_source = ConfigSource::ConfigFile(src_name.clone());
        }
        if let Some(m) = file_cfg.model_dir {
            config.model_dir = m;
            config.model_dir_source = ConfigSource::ConfigFile(src_name.clone());
        }
        if let Some(f) = file_cfg.output_format {
            config.output_format = f;
            config.output_format_source = ConfigSource::ConfigFile(src_name.clone());
        }
    }

    // 2. Check Environment Variables
    if let Ok(env_p) = env::var("DRISHTI_PYTHON_PATH") {
        if !env_p.trim().is_empty() {
            config.python_path = env_p;
            config.python_path_source = ConfigSource::Environment;
        }
    }
    if let Ok(env_s) = env::var("DRISHTI_SCRIPT_PATH") {
        if !env_s.trim().is_empty() {
            config.script_path = env_s;
            config.script_path_source = ConfigSource::Environment;
        }
    }
    if let Ok(env_m) = env::var("DRISHTI_MODEL_DIR") {
        if !env_m.trim().is_empty() {
            config.model_dir = env_m;
            config.model_dir_source = ConfigSource::Environment;
        }
    }
    if let Ok(env_f) = env::var("DRISHTI_OUTPUT_FORMAT") {
        if !env_f.trim().is_empty() {
            config.output_format = env_f;
            config.output_format_source = ConfigSource::Environment;
        }
    }

    // 3. Apply CLI Overrides (Highest Precedence)
    if let Some(cli_p) = overrides.python_path {
        config.python_path = cli_p;
        config.python_path_source = ConfigSource::CliOverride;
    }
    if let Some(cli_s) = overrides.script_path {
        config.script_path = cli_s;
        config.script_path_source = ConfigSource::CliOverride;
    }
    if let Some(cli_m) = overrides.model_dir {
        config.model_dir = cli_m;
        config.model_dir_source = ConfigSource::CliOverride;
    }
    if let Some(cli_f) = overrides.output_format {
        config.output_format = cli_f;
        config.output_format_source = ConfigSource::CliOverride;
    }

    // 4. Candidate Path Normalization for Default Relative Paths
    if config.script_path_source == ConfigSource::Default
        && !PathBuf::from(&config.script_path).exists()
    {
        let mut script_candidates = vec![
            PathBuf::from("ML/data_pipeline/inference.py"),
            PathBuf::from("../ML/data_pipeline/inference.py"),
            PathBuf::from("../../ML/data_pipeline/inference.py"),
        ];
        if let Ok(home) = env::var("HOME") {
            script_candidates
                .push(PathBuf::from(home).join("Desktop/Drishti/ML/data_pipeline/inference.py"));
        }
        if let Some(found) = script_candidates.iter().find(|p| p.exists()) {
            config.script_path = found.to_string_lossy().to_string();
        }
    }

    if config.model_dir_source == ConfigSource::Default
        && !PathBuf::from(&config.model_dir).exists()
    {
        let mut model_candidates = vec![
            PathBuf::from("ML/data_pipeline/models"),
            PathBuf::from("../ML/data_pipeline/models"),
            PathBuf::from("../../ML/data_pipeline/models"),
        ];
        if let Ok(home) = env::var("HOME") {
            model_candidates
                .push(PathBuf::from(home).join("Desktop/Drishti/ML/data_pipeline/models"));
        }
        if let Some(found) = model_candidates.iter().find(|p| p.exists()) {
            config.model_dir = found.to_string_lossy().to_string();
        }
    }

    // Validate format value
    if config.output_format != "pretty" && config.output_format != "json" {
        return Err(ConfigError::InvalidValue(
            "output_format".into(),
            format!(
                "Supported formats are 'pretty' or 'json', got '{}'",
                config.output_format
            ),
        ));
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::Builder;

    #[test]
    fn test_config_precedence_defaults() {
        env::set_var(
            "DRISHTI_CONFIG_FILE",
            "/non_existent_drishti_test_config.toml",
        );
        env::remove_var("DRISHTI_PYTHON_PATH");
        env::remove_var("DRISHTI_SCRIPT_PATH");
        env::remove_var("DRISHTI_MODEL_DIR");
        env::remove_var("DRISHTI_OUTPUT_FORMAT");

        let config = resolve_config(ConfigOverride::default()).unwrap();
        assert_eq!(config.python_path, "python3");
        assert_eq!(config.output_format, "pretty");
        assert_eq!(config.python_path_source, ConfigSource::Default);

        env::remove_var("DRISHTI_CONFIG_FILE");
    }

    #[test]
    fn test_config_precedence_file_and_cli_override() {
        let mut tmp_file = Builder::new().suffix(".toml").tempfile().unwrap();
        writeln!(
            tmp_file,
            r#"
python_path = "python_from_toml"
output_format = "json"
"#
        )
        .unwrap();

        env::set_var("DRISHTI_CONFIG_FILE", tmp_file.path());

        let mut overrides = ConfigOverride::default();
        overrides.python_path = Some("python_from_cli".into());

        let config = resolve_config(overrides).unwrap();

        // CLI override wins for python_path
        assert_eq!(config.python_path, "python_from_cli");
        assert_eq!(config.python_path_source, ConfigSource::CliOverride);

        // File wins for output_format
        assert_eq!(config.output_format, "json");
        assert!(matches!(
            config.output_format_source,
            ConfigSource::ConfigFile(_)
        ));

        env::remove_var("DRISHTI_CONFIG_FILE");
    }

    #[test]
    fn test_invalid_output_format_error() {
        let mut overrides = ConfigOverride::default();
        overrides.output_format = Some("invalid_format".into());
        let res = resolve_config(overrides);
        assert!(matches!(res, Err(ConfigError::InvalidValue(_, _))));
    }
}
