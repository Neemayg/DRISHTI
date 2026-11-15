mod doctor;

use drishti_config::{resolve_config, ConfigOverride};
use drishti_core::{analyze_incident_file, CoreError};
use drishti_inference::{InferenceError, MockInferenceEngine, PythonModelAdapter};
use drishti_ingest::IngestError;
use drishti_output::{render_incident, OutputFormat};
use std::env;
use std::process;

const VERSION: &str = "0.1.0";

fn print_help() {
    println!(
        r#"DRISHTI — Dynamic Risk Intelligence for Security Threat Identification

USAGE:
    drishti [OPTIONS] <COMMAND>

COMMANDS:
    analyze <input_file>    Analyze network security telemetry file into correlated Threat Incidents
    doctor                  Diagnose local DRISHTI installation readiness & dependencies

FLAGS:
    --json                  Output raw canonical JSON instead of pretty terminal tables
    --format <format>       Output format: 'json' or 'pretty' (default: pretty)
    --mock                  Force mock/fixture inference mode (Test mode only)
    --help, -h              Print help information
    --version, -v           Print version information
"#
    );
}

fn print_usage_error(msg: &str, use_json: bool) -> ! {
    if use_json {
        let json_err = serde_json::json!({
            "error": true,
            "code": 1,
            "kind": "UsageError",
            "message": format!("Error: {}", msg)
        });
        eprintln!("{}", json_err);
    } else {
        eprintln!("Error: {}", msg);
        eprintln!("Usage: drishti analyze <input_file> [--json] [--format json] [--mock]");
    }
    process::exit(1);
}

fn handle_core_error(err: CoreError, use_json: bool) -> ! {
    let (code, kind, msg) = match err {
        CoreError::IngestFailed(ingest_err) => match ingest_err {
            IngestError::FileNotFound(path) => (
                2,
                "FileNotFound",
                format!("File not found: '{}'", path),
            ),
            IngestError::EmptyFile(path) => (
                2,
                "EmptyFile",
                format!("Empty telemetry file: '{}'", path),
            ),
            IngestError::UnsupportedFormat(path, ext) => (
                2,
                "UnsupportedFormat",
                format!(
                    "Unsupported file extension '.{}' for '{}'. DRISHTI requires JSON telemetry (.json or .jsonl).",
                    ext, path
                ),
            ),
            IngestError::ParseError(path, details) => (
                2,
                "ParseError",
                format!("Invalid telemetry schema or JSON syntax in '{}': {}", path, details),
            ),
            IngestError::IoError(path, details) => (
                2,
                "IoError",
                format!("Failed to read telemetry file '{}': {}", path, details),
            ),
        },
        CoreError::InferenceFailed(inf_err) => match inf_err {
            InferenceError::ModelUnavailable(msg) => (3, "ModelUnavailable", format!("ML Model Unavailable: {}", msg)),
            InferenceError::EngineNotConfigured(msg) => (3, "EngineNotConfigured", format!("Engine Configuration Failure: {}", msg)),
            InferenceError::InvalidInput(msg) => (2, "InvalidInput", format!("Invalid Input Payload for ML Inference: {}", msg)),
            InferenceError::ExecutionFailed(msg) => (3, "ExecutionFailed", format!("Real ML Inference Execution Failed: {}", msg)),
        },
    };

    if use_json {
        let json_err = serde_json::json!({
            "error": true,
            "code": code,
            "kind": kind,
            "message": format!("Error: {}", msg)
        });
        eprintln!("{}", json_err);
    } else {
        eprintln!("Error: {}", msg);
    }
    process::exit(code);
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        process::exit(0);
    }

    let global_use_json = args.iter().any(|a| a == "--json" || a == "--format=json")
        || args
            .windows(2)
            .any(|w| w[0] == "--format" && w[1] == "json");

    match args[1].as_str() {
        "--help" | "-h" | "help" => {
            print_help();
        }
        "--version" | "-v" | "version" => {
            println!("drishti {}", VERSION);
        }
        "doctor" => {
            let (report, exit_code) = doctor::run_diagnostics(VERSION, global_use_json);
            let rendered = doctor::render_doctor_report(&report, global_use_json);
            println!("{}", rendered);
            process::exit(exit_code);
        }
        "analyze" => {
            let analyze_args = &args[2..];
            let mut use_json = global_use_json;
            let mut force_mock = false;
            let mut input_path: Option<String> = None;
            let mut skip_next = false;
            let mut cli_overrides = ConfigOverride::default();

            for (idx, arg) in analyze_args.iter().enumerate() {
                if skip_next {
                    skip_next = false;
                    continue;
                }
                match arg.as_str() {
                    "--json" => {
                        use_json = true;
                        cli_overrides.output_format = Some("json".into());
                    }
                    "--mock" => force_mock = true,
                    "--format=json" => {
                        use_json = true;
                        cli_overrides.output_format = Some("json".into());
                    }
                    "--format=pretty" => {
                        use_json = false;
                        cli_overrides.output_format = Some("pretty".into());
                    }
                    "--format" => {
                        if idx + 1 < analyze_args.len() {
                            let fmt = &analyze_args[idx + 1];
                            if fmt == "json" {
                                use_json = true;
                                cli_overrides.output_format = Some("json".into());
                            } else if fmt == "pretty" {
                                use_json = false;
                                cli_overrides.output_format = Some("pretty".into());
                            } else {
                                print_usage_error(
                                    &format!(
                                        "Invalid format '{}'. Supported options: 'json', 'pretty'.",
                                        fmt
                                    ),
                                    use_json,
                                );
                            }
                            skip_next = true;
                        } else {
                            print_usage_error(
                                "Flag '--format' requires a value ('json' or 'pretty').",
                                use_json,
                            );
                        }
                    }
                    "--help" | "-h" => {
                        print_help();
                        process::exit(0);
                    }
                    flag if flag.starts_with('-') => {
                        print_usage_error(
                            &format!("Unknown flag '{}' for 'analyze' command.", flag),
                            use_json,
                        );
                    }
                    path => {
                        if input_path.is_none() {
                            input_path = Some(path.to_string());
                        } else {
                            print_usage_error(
                                &format!("Unexpected extra positional argument '{}'.", path),
                                use_json,
                            );
                        }
                    }
                }
            }

            let input_path = match input_path {
                Some(p) => p,
                None => print_usage_error(
                    "'analyze' command requires an input telemetry file path.",
                    use_json,
                ),
            };

            let resolved_cfg = match resolve_config(cli_overrides) {
                Ok(cfg) => cfg,
                Err(e) => {
                    eprintln!("Error: Configuration resolution failed: {}", e);
                    process::exit(1);
                }
            };

            let format = if resolved_cfg.output_format == "json" {
                OutputFormat::Json
            } else {
                OutputFormat::PrettyTable
            };

            if force_mock {
                let mock_engine = MockInferenceEngine;
                match analyze_incident_file(&input_path, &mock_engine) {
                    Ok(incident) => {
                        let rendered = render_incident(&incident, format);
                        println!("{}", rendered);
                    }
                    Err(e) => handle_core_error(e, use_json),
                }
            } else {
                let adapter = PythonModelAdapter::with_custom_paths(
                    resolved_cfg.python_path,
                    resolved_cfg.script_path,
                );
                match analyze_incident_file(&input_path, &adapter) {
                    Ok(incident) => {
                        let rendered = render_incident(&incident, format);
                        println!("{}", rendered);
                    }
                    Err(e) => handle_core_error(e, use_json),
                }
            }
        }
        unknown => {
            if global_use_json {
                let json_err = serde_json::json!({
                    "error": true,
                    "code": 1,
                    "kind": "UsageError",
                    "message": format!("Error: Unknown command or flag '{}'", unknown)
                });
                eprintln!("{}", json_err);
            } else {
                eprintln!("Error: Unknown command or flag '{}'", unknown);
                print_help();
            }
            process::exit(1);
        }
    }
}
