use drishti_domain::{ActionType, Incident, ProgressionStatus, Severity};
use std::env;
use std::path::PathBuf;
use std::process::Command;

fn get_sample_path(filename: &str) -> String {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".into());
    let path = PathBuf::from(manifest_dir)
        .join("../../data/samples")
        .join(filename);
    path.canonicalize()
        .unwrap_or(path)
        .to_string_lossy()
        .to_string()
}

#[test]
fn test_cli_version_flag() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("--version")
        .output()
        .expect("Failed to execute drishti CLI");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("drishti 0.1.0"));
}

#[test]
fn test_cli_doctor_command_pretty() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("doctor")
        .output()
        .expect("Failed to execute drishti CLI");

    assert!(
        output.status.success(),
        "Doctor failed: Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("DRISHTI SYSTEM DIAGNOSTICS"));
    assert!(stdout.contains("CLI runtime"));
    assert!(stdout.contains("Configuration"));
    assert!(stdout.contains("Python interpreter"));
    assert!(stdout.contains("STATUS: READY"));
}

#[test]
fn test_cli_doctor_command_json() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("doctor")
        .arg("--json")
        .output()
        .expect("Failed to execute drishti CLI");

    assert!(
        output.status.success(),
        "Doctor --json failed: Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let val: serde_json::Value =
        serde_json::from_str(&stdout).expect("drishti doctor --json must output valid JSON report");

    assert_eq!(val["status"], "READY");
    assert_eq!(val["healthy"], true);
    assert!(val["checks"].as_array().unwrap().len() >= 6);
}

#[test]
fn test_cli_unknown_command_exit_code_1() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("unknown_command_xyz")
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Error: Unknown command or flag 'unknown_command_xyz'"));
}

#[test]
fn test_cli_missing_argument_exit_code_1() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("analyze")
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Error: 'analyze' command requires an input telemetry file path."));
}

#[test]
fn test_cli_unknown_flag_exit_code_1() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let sample = get_sample_path("valid_progression_incident.json");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--bogus-flag")
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Error: Unknown flag '--bogus-flag' for 'analyze' command."));
}

#[test]
fn test_cli_invalid_format_value_exit_code_1() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let sample = get_sample_path("valid_progression_incident.json");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--format")
        .arg("xml")
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Invalid format 'xml'. Supported options: 'json', 'pretty'."));
}

#[test]
fn test_cli_malformed_json_exit_code_2() {
    use std::io::Write;
    let mut tmp_file = tempfile::Builder::new().suffix(".json").tempfile().unwrap();
    writeln!(tmp_file, "{{ invalid_json_syntax").unwrap();

    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(tmp_file.path())
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Invalid telemetry schema or JSON syntax"));
}

#[test]
fn test_cli_schema_mismatch_exit_code_2() {
    use std::io::Write;
    let mut tmp_file = tempfile::Builder::new().suffix(".json").tempfile().unwrap();
    writeln!(tmp_file, r#"{{"unexpected_field": 123}}"#).unwrap();

    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(tmp_file.path())
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Failed to parse payload. Expected telemetry JSON object or array"));
}

#[test]
fn test_cli_json_mode_error_isolation() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg("missing_file.json")
        .arg("--json")
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(2));
    assert!(
        output.stdout.is_empty(),
        "Stdout must remain completely clean on error in --json mode"
    );

    let stderr = String::from_utf8_lossy(&output.stderr);
    let json_err: serde_json::Value =
        serde_json::from_str(&stderr).expect("Stderr in --json mode must contain valid JSON error");

    assert_eq!(json_err["error"], true);
    assert_eq!(json_err["code"], 2);
    assert_eq!(json_err["kind"], "FileNotFound");
}

#[test]
fn test_cli_help_flag() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("--help")
        .output()
        .expect("Failed to execute drishti CLI");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("analyze <input_file>"));
}

#[test]
fn test_cli_analyze_mock_mode() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let sample = get_sample_path("valid_progression_incident.json");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--mock")
        .output()
        .expect("Failed to execute drishti CLI");

    assert!(
        output.status.success(),
        "Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("DRISHTI CORRELATED SECURITY INCIDENT"));
    assert!(stdout.contains("Execution Status: [MOCK / UNINTEGRATED ML]"));
}

#[test]
fn test_cli_analyze_real_model_mode() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let sample = get_sample_path("valid_progression_incident.json");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .output()
        .expect("Failed to execute drishti CLI");

    assert!(
        output.status.success(),
        "CLI analyze failed: Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Execution Status: [PRODUCTION - LIVE MODEL]"));
    assert!(stdout.contains("Target Host IP  : 192.168.1.105"));
    assert!(stdout.contains("POL-DEFENSE-RULES-v1.0"));
    assert!(stdout.contains("WAITING FOR HUMAN APPROVAL"));
}

#[test]
fn test_cli_analyze_json_format() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let sample = get_sample_path("valid_progression_incident.json");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--json")
        .output()
        .expect("Failed to execute drishti CLI");

    assert!(
        output.status.success(),
        "Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(r#""policy_id": "POL-DEFENSE-RULES-v1.0""#));
    assert!(stdout.contains(r#""action_type": "InspectPayload""#));
}

#[test]
fn test_cli_analyze_json_contract_fields() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let sample = get_sample_path("valid_progression_incident.json");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--json")
        .output()
        .expect("Failed to execute drishti CLI");

    assert!(
        output.status.success(),
        "Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);

    let incident: Incident = serde_json::from_str(&stdout).expect(
        "CLI output in --json mode must deserialize cleanly into canonical Incident struct",
    );

    assert!(incident.title.contains("Correlated Threat Incident"));
    assert_eq!(incident.src_ip.as_deref(), Some("192.168.1.105"));
    assert!(
        matches!(
            incident.progression_status,
            ProgressionStatus::Unconfirmed | ProgressionStatus::None
        ),
        "Progression status must be Unconfirmed or None, got {:?}",
        incident.progression_status
    );
    assert!((incident.incident_confidence.value() - 0.4436).abs() < 0.001);
    assert_eq!(incident.incident_risk.value, 38.8);
    assert_eq!(incident.severity, Severity::Medium);
    assert_eq!(incident.recommendation.policy_id, "POL-DEFENSE-RULES-v1.0");
    assert_eq!(
        incident.recommendation.action_type,
        ActionType::InspectPayload
    );

    // Eligible actions verification
    assert!(incident
        .recommendation
        .eligible_actions
        .contains(&ActionType::Monitor));
    assert!(incident
        .recommendation
        .eligible_actions
        .contains(&ActionType::InspectPayload));

    // Blocked actions verification
    let blocked_isolate = incident
        .recommendation
        .blocked_actions
        .iter()
        .find(|b| b.action == ActionType::IsolateHost);
    assert!(
        blocked_isolate.is_some(),
        "IsolateHost must be in blocked_actions"
    );
    assert!(
        blocked_isolate.unwrap().reason.contains("44.4%")
            && blocked_isolate.unwrap().reason.contains("65"),
        "Blocked reason was: {}",
        blocked_isolate.unwrap().reason
    );

    // Evidence and grounded claims verification
    assert!(!incident.evidence.is_empty());
    assert!(!incident.grounded_claims.is_empty());

    // Human decision state verification
    assert_eq!(incident.human_decision, None);
    assert_eq!(incident.audit_trail.human_decision, None);
}

#[test]
fn test_cli_analyze_json_flag_variations() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let sample = get_sample_path("valid_progression_incident.json");

    // Test --format json
    let output1 = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--format")
        .arg("json")
        .output()
        .expect("Failed to execute drishti CLI");
    assert!(output1.status.success());
    let stdout1 = String::from_utf8_lossy(&output1.stdout);
    assert!(stdout1.contains(r#""policy_id": "POL-DEFENSE-RULES-v1.0""#));

    // Test --format=json
    let output2 = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--format=json")
        .output()
        .expect("Failed to execute drishti CLI");
    assert!(output2.status.success());
    let stdout2 = String::from_utf8_lossy(&output2.stdout);
    assert!(stdout2.contains(r#""policy_id": "POL-DEFENSE-RULES-v1.0""#));
}

#[test]
fn test_cli_analyze_json_deterministic() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let sample = get_sample_path("valid_progression_incident.json");

    let out1 = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--json")
        .output()
        .unwrap();
    let out2 = Command::new(bin_path)
        .arg("analyze")
        .arg(&sample)
        .arg("--json")
        .output()
        .unwrap();

    let inc1: Incident = serde_json::from_str(&String::from_utf8_lossy(&out1.stdout)).unwrap();
    let inc2: Incident = serde_json::from_str(&String::from_utf8_lossy(&out2.stdout)).unwrap();

    assert_eq!(inc1.title, inc2.title);
    assert_eq!(inc1.src_ip, inc2.src_ip);
    assert_eq!(inc1.progression_status, inc2.progression_status);
    assert_eq!(
        inc1.incident_confidence.value(),
        inc2.incident_confidence.value()
    );
    assert_eq!(inc1.incident_risk.value, inc2.incident_risk.value);
    assert_eq!(inc1.recommendation, inc2.recommendation);
    assert_eq!(inc1.evidence.len(), inc2.evidence.len());
}

#[test]
fn test_cli_analyze_json_error_output() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg("non_existent_file_9999.json")
        .arg("--json")
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    let error_val: serde_json::Value =
        serde_json::from_str(&stderr).expect("Error in --json mode must be valid JSON");

    assert_eq!(error_val["error"], true);
    assert_eq!(error_val["code"], 2);
    assert_eq!(error_val["kind"], "FileNotFound");
    assert!(error_val["message"]
        .as_str()
        .unwrap()
        .contains("non_existent_file_9999.json"));
}

#[test]
fn test_cli_analyze_file_not_found_exit_code() {
    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg("non_existent_file_9999.json")
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Error: File not found"));
}

#[test]
fn test_cli_analyze_unsupported_format_exit_code() {
    use std::io::Write;
    let mut tmp_file = tempfile::Builder::new().suffix(".txt").tempfile().unwrap();
    writeln!(tmp_file, "text data").unwrap();

    let bin_path = env!("CARGO_BIN_EXE_drishti");
    let output = Command::new(bin_path)
        .arg("analyze")
        .arg(tmp_file.path())
        .output()
        .expect("Failed to execute drishti CLI");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Unsupported file extension '.txt'"));
}
