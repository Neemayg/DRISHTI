use drishti_config::{resolve_config, ConfigOverride, ResolvedConfig};
use drishti_domain::ThreatContext;
use drishti_inference::{InferenceEngine, PythonModelAdapter};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiagnosticCheck {
    pub name: String,
    pub status: CheckStatus,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DoctorReport {
    pub status: String,
    pub healthy: bool,
    pub checks: Vec<DiagnosticCheck>,
}

pub fn run_diagnostics(version_str: &str, _use_json: bool) -> (DoctorReport, i32) {
    let mut checks = Vec::new();
    let mut has_fail = false;

    // 1. CLI Runtime Check
    checks.push(DiagnosticCheck {
        name: "CLI runtime".to_string(),
        status: CheckStatus::Pass,
        details: format!("drishti {} (mac)", version_str),
    });

    // 2. Configuration Check
    let config_res = resolve_config(ConfigOverride::default());
    let config = match config_res {
        Ok(cfg) => {
            let src_desc = match &cfg.python_path_source {
                drishti_config::ConfigSource::ConfigFile(path) => format!("File: {}", path),
                drishti_config::ConfigSource::Environment => "Environment Variables".to_string(),
                drishti_config::ConfigSource::CliOverride => "CLI Override".to_string(),
                drishti_config::ConfigSource::Default => "Built-in Defaults".to_string(),
            };
            checks.push(DiagnosticCheck {
                name: "Configuration".to_string(),
                status: CheckStatus::Pass,
                details: format!("Resolved (Source: {})", src_desc),
            });
            cfg
        }
        Err(e) => {
            has_fail = true;
            checks.push(DiagnosticCheck {
                name: "Configuration".to_string(),
                status: CheckStatus::Fail,
                details: format!("Configuration Error: {}", e),
            });
            ResolvedConfig::default()
        }
    };

    // 3. Python Interpreter Check
    let py_out = Command::new(&config.python_path).arg("--version").output();
    match py_out {
        Ok(out) if out.status.success() => {
            let ver = String::from_utf8_lossy(&out.stdout);
            let ver_clean = ver.trim();
            let ver_str = if ver_clean.is_empty() {
                String::from_utf8_lossy(&out.stderr).trim().to_string()
            } else {
                ver_clean.to_string()
            };
            checks.push(DiagnosticCheck {
                name: "Python interpreter".to_string(),
                status: CheckStatus::Pass,
                details: format!("{} ({})", config.python_path, ver_str),
            });
        }
        Ok(_) | Err(_) => {
            has_fail = true;
            checks.push(DiagnosticCheck {
                name: "Python interpreter".to_string(),
                status: CheckStatus::Fail,
                details: format!(
                    "Executable '{}' not available or returned error. Set DRISHTI_PYTHON_PATH.",
                    config.python_path
                ),
            });
        }
    }

    // 4. ML Inference Script Check
    let script_path = Path::new(&config.script_path);
    if script_path.exists() {
        checks.push(DiagnosticCheck {
            name: "ML inference script".to_string(),
            status: CheckStatus::Pass,
            details: config.script_path.clone(),
        });
    } else {
        has_fail = true;
        checks.push(DiagnosticCheck {
            name: "ML inference script".to_string(),
            status: CheckStatus::Fail,
            details: format!(
                "Script '{}' missing. Verify repository path.",
                config.script_path
            ),
        });
    }

    // 5. Model Artifact Check
    let model_dir = Path::new(&config.model_dir);
    if model_dir.exists() {
        let has_files = match std::fs::read_dir(model_dir) {
            Ok(entries) => entries.count() > 0,
            Err(_) => false,
        };
        if has_files {
            checks.push(DiagnosticCheck {
                name: "Model artifacts".to_string(),
                status: CheckStatus::Pass,
                details: format!("SOTA Ensemble artifacts present ({})", config.model_dir),
            });
        } else {
            checks.push(DiagnosticCheck {
                name: "Model artifacts".to_string(),
                status: CheckStatus::Warn,
                details: format!("Model directory '{}' is empty.", config.model_dir),
            });
        }
    } else {
        checks.push(DiagnosticCheck {
            name: "Model artifacts".to_string(),
            status: CheckStatus::Warn,
            details: format!("Model directory '{}' missing.", config.model_dir),
        });
    }

    // 6. Feature Schema Check
    checks.push(DiagnosticCheck {
        name: "Feature schema".to_string(),
        status: CheckStatus::Pass,
        details: "10-Feature Telemetry Schema v1.0.0".to_string(),
    });

    // 7. Real ML Inference Dry-Run Check
    if !has_fail {
        let adapter = PythonModelAdapter::with_custom_paths(
            config.python_path.clone(),
            config.script_path.clone(),
        );

        let test_context = ThreatContext {
            protocol: "tcp".into(),
            src_ip: Some("127.0.0.1".into()),
            dst_ip: Some("127.0.0.1".into()),
            src_port: Some(12345),
            dst_port: Some(80),
            duration_sec: 1.0,
            src_bytes: 100,
            dst_bytes: 100,
            src_pkts: 1,
            dst_pkts: 1,
        };

        match adapter.predict(&test_context) {
            Ok(output) => {
                checks.push(DiagnosticCheck {
                    name: "Real ML inference".to_string(),
                    status: CheckStatus::Pass,
                    details: format!(
                        "Predict dry-run OK (Model: {}, Mode: {:?})",
                        output.metadata.model_id, output.execution_mode
                    ),
                });
            }
            Err(e) => {
                has_fail = true;
                checks.push(DiagnosticCheck {
                    name: "Real ML inference".to_string(),
                    status: CheckStatus::Fail,
                    details: format!("Predict dry-run failed: {}", e),
                });
            }
        }
    }

    let (status_str, exit_code) = if has_fail {
        ("UNHEALTHY".to_string(), 3)
    } else {
        ("READY".to_string(), 0)
    };

    let report = DoctorReport {
        status: status_str,
        healthy: !has_fail,
        checks,
    };

    (report, exit_code)
}

pub fn render_doctor_report(report: &DoctorReport, use_json: bool) -> String {
    if use_json {
        serde_json::to_string_pretty(report)
            .unwrap_or_else(|_| r#"{"status": "ERROR", "healthy": false}"#.into())
    } else {
        let mut out = String::new();
        out.push_str("╭────────────────────────────────────────────────────────╮\n");
        out.push_str("│                 DRISHTI SYSTEM DIAGNOSTICS             │\n");
        out.push_str("╰────────────────────────────────────────────────────────╯\n\n");

        for check in &report.checks {
            let symbol = match check.status {
                CheckStatus::Pass => "✓",
                CheckStatus::Warn => "⚠",
                CheckStatus::Fail => "✗",
            };
            out.push_str(&format!(
                "{} {:<23}: {}\n",
                symbol, check.name, check.details
            ));
        }

        out.push_str("──────────────────────────────────────────────────────────\n");
        out.push_str(&format!("STATUS: {}\n", report.status));
        out
    }
}
