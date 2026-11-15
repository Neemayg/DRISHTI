use drishti_domain::{
    Confidence, Evidence, EvidenceDirection, EvidenceSource, ExecutionMode, Severity,
    ThreatCategory, ThreatClassification, ThreatContext,
};
use serde::{Deserialize, Serialize};
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum InferenceError {
    #[error("Production ML model adapter not configured: {0}")]
    EngineNotConfigured(String),
    #[error("Invalid input telemetry payload: {0}")]
    InvalidInput(String),
    #[error("ML model unavailable: {0}")]
    ModelUnavailable(String),
    #[error("Inference execution failure: {0}")]
    ExecutionFailed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelMetadata {
    pub model_id: String,
    pub model_version: String,
    pub schema_version: String,
    pub preprocessing_version: String,
    pub label_mapping_version: String,
}

impl Default for ModelMetadata {
    fn default() -> Self {
        Self {
            model_id: "drishti-sota-ensemble".into(),
            model_version: "SOTA-MAX-v4.0".into(),
            schema_version: "1.0.0".into(),
            preprocessing_version: "1.0.0".into(),
            label_mapping_version: "1.0.0".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceOutput {
    pub is_malicious: bool,
    pub classification: ThreatClassification,
    pub confidence: Confidence,
    pub suggested_severity: Severity,
    pub evidence: Vec<Evidence>,
    pub metadata: ModelMetadata,
    pub execution_mode: ExecutionMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PythonThreatPayload {
    pub is_malicious: Option<bool>,
    pub classification: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PythonEvidenceItem {
    pub feature: Option<String>,
    pub value: Option<String>,
    pub significance: Option<String>,
    pub source: Option<String>,
}

/// Machine-readable response payload returned by Python ML inference script.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PythonInferenceResponse {
    pub schema_version: Option<String>,
    pub model_id: Option<String>,
    pub model_version: Option<String>,
    pub preprocessing_version: Option<String>,
    pub label_mapping_version: Option<String>,
    pub is_malicious: Option<bool>,
    pub threat_classification: Option<String>,
    pub threat: Option<PythonThreatPayload>,
    pub confidence_score: Option<f64>,
    pub risk_score: Option<i32>,
    pub risk_level: Option<String>,
    pub severity: Option<String>,
    pub evidence: Option<Vec<PythonEvidenceItem>>,
    pub explanation: Option<serde_json::Value>,
    pub error: Option<String>,
    pub error_type: Option<String>,
}

/// Abstract contract for ML threat inference.
pub trait InferenceEngine: Send + Sync {
    fn predict(&self, context: &ThreatContext) -> Result<InferenceOutput, InferenceError>;
    fn metadata(&self) -> ModelMetadata;
}

/// Production Python Model Subprocess Adapter (CH1 Real Integration).
pub struct PythonModelAdapter {
    python_bin: String,
    script_path: PathBuf,
}

impl PythonModelAdapter {
    pub fn new() -> Result<Self, InferenceError> {
        let python_bin = env::var("DRISHTI_PYTHON_PATH").unwrap_or_else(|_| "python3".into());

        // Resolve script path relative to workspace, working directory, or user home
        let mut script_candidates = vec![
            PathBuf::from("ML/data_pipeline/inference.py"),
            PathBuf::from("../ML/data_pipeline/inference.py"),
            PathBuf::from("../../ML/data_pipeline/inference.py"),
        ];
        if let Ok(home) = env::var("HOME") {
            script_candidates.push(PathBuf::from(home).join("Desktop/Drishti/ML/data_pipeline/inference.py"));
        }

        let script_path = script_candidates
            .iter()
            .find(|p| p.exists())
            .cloned()
            .ok_or_else(|| {
                InferenceError::ModelUnavailable(
                    "ML inference script 'ML/data_pipeline/inference.py' not found.".into(),
                )
            })?;

        Ok(Self {
            python_bin,
            script_path,
        })
    }

    pub fn with_custom_paths<P: AsRef<Path>>(python_bin: String, script_path: P) -> Self {
        Self {
            python_bin,
            script_path: script_path.as_ref().to_path_buf(),
        }
    }
}

impl InferenceEngine for PythonModelAdapter {
    fn predict(&self, context: &ThreatContext) -> Result<InferenceOutput, InferenceError> {
        // Construct temporary JSON input payload
        let payload = serde_json::json!({
            "protocol": context.protocol,
            "duration_sec": context.duration_sec,
            "src_bytes": context.src_bytes,
            "dst_bytes": context.dst_bytes,
            "src_pkts": context.src_pkts,
            "dst_pkts": context.dst_pkts
        });

        let json_str = serde_json::to_string(&payload)
            .map_err(|e| InferenceError::InvalidInput(e.to_string()))?;

        // Invoke Python script via direct process argument array (No shell interpolation)
        let output = Command::new(&self.python_bin)
            .arg(&self.script_path)
            .arg("--json-input")
            .arg(&json_str)
            .output()
            .map_err(|e| {
                InferenceError::ExecutionFailed(format!(
                    "Failed to execute Python binary '{}': {}",
                    self.python_bin, e
                ))
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout);

        let response: PythonInferenceResponse = serde_json::from_str(&stdout).map_err(|e| {
            let stderr = String::from_utf8_lossy(&output.stderr);
            InferenceError::ExecutionFailed(format!(
                "Failed to parse Python model response JSON: {}. Stdout: '{}', Stderr: '{}'",
                e, stdout, stderr
            ))
        })?;

        if let Some(err) = response.error {
            let err_type = response.error_type.as_deref().unwrap_or("UNKNOWN");
            return match err_type {
                "MODEL_UNAVAILABLE" => Err(InferenceError::ModelUnavailable(err)),
                "INVALID_INPUT" => Err(InferenceError::InvalidInput(err)),
                _ => Err(InferenceError::ExecutionFailed(err)),
            };
        }

        let is_malicious = response
            .threat
            .as_ref()
            .and_then(|t| t.is_malicious)
            .or(response.is_malicious)
            .unwrap_or(false);

        let class_str_opt = response
            .threat
            .as_ref()
            .and_then(|t| t.classification.clone())
            .or(response.threat_classification.clone());
        let class_str = class_str_opt.as_deref().unwrap_or("Unknown");
        let confidence_val = response.confidence_score.unwrap_or(0.0);

        let category = match class_str {
            "Normal" => ThreatCategory::Normal,
            "Exploitation" => ThreatCategory::Exploitation,
            "Botnet" => ThreatCategory::Botnet,
            "DoS" => ThreatCategory::DoS,
            "Probe" => ThreatCategory::Probe,
            "Other" => ThreatCategory::Other,
            other => ThreatCategory::Unknown(other.to_string()),
        };

        let severity_str = response
            .severity
            .as_deref()
            .or(response.risk_level.as_deref());

        let severity = match severity_str {
            Some(s) if s.eq_ignore_ascii_case("Critical") => Severity::Critical,
            Some(s) if s.eq_ignore_ascii_case("High") => Severity::High,
            Some(s) if s.eq_ignore_ascii_case("Medium") => Severity::Medium,
            Some(s) if s.eq_ignore_ascii_case("Low") => Severity::Low,
            _ => {
                if is_malicious && confidence_val > 0.7 {
                    Severity::High
                } else if is_malicious {
                    Severity::Medium
                } else {
                    Severity::Low
                }
            }
        };

        let mut evidence = Vec::new();
        if let Some(items) = response.evidence {
            for (idx, item) in items.into_iter().enumerate() {
                if let (Some(feat), Some(val)) = (item.feature, item.value) {
                    evidence.push(Evidence {
                        id: format!("EV-MODEL-{:03}", idx + 1),
                        feature_name: feat,
                        observed_value: val,
                        importance_weight: 0.5,
                        direction: EvidenceDirection::IncreasedRisk,
                        source: EvidenceSource::ModelAttribution,
                    });
                }
            }
        } else if let Some(serde_json::Value::Array(exps)) = response.explanation {
            for (idx, exp_val) in exps.into_iter().enumerate() {
                if let Some(exp) = exp_val.as_str() {
                    let (feat, val) = parse_feature_and_val(exp);
                    evidence.push(Evidence {
                        id: format!("EV-MODEL-{:03}", idx + 1),
                        feature_name: feat,
                        observed_value: val,
                        importance_weight: 0.5,
                        direction: EvidenceDirection::IncreasedRisk,
                        source: EvidenceSource::ModelAttribution,
                    });
                }
            }
        }

        let metadata = ModelMetadata {
            model_id: response
                .model_id
                .unwrap_or_else(|| "drishti-sota-ensemble".into()),
            model_version: response
                .model_version
                .unwrap_or_else(|| "SOTA-MAX-v4.0".into()),
            schema_version: response.schema_version.unwrap_or_else(|| "1.0.0".into()),
            preprocessing_version: response
                .preprocessing_version
                .unwrap_or_else(|| "1.0.0".into()),
            label_mapping_version: response
                .label_mapping_version
                .unwrap_or_else(|| "1.0.0".into()),
        };

        Ok(InferenceOutput {
            is_malicious,
            classification: ThreatClassification {
                category,
                family_name: if is_malicious {
                    Some(format!("SOTA ML Model Classification: {}", class_str))
                } else {
                    None
                },
            },
            confidence: Confidence::new(confidence_val),
            suggested_severity: severity,
            evidence,
            metadata,
            execution_mode: ExecutionMode::Production,
        })
    }

    fn metadata(&self) -> ModelMetadata {
        ModelMetadata::default()
    }
}

fn parse_feature_and_val(exp: &str) -> (String, String) {
    // Converts "High bytes_per_packet_src (210.00) strongly influenced..." into ("bytes_per_packet_src", "210.00")
    if let Some(start) = exp.find("High ") {
        if let Some(paren_open) = exp.find('(') {
            let feat = exp[start + 5..paren_open].trim().to_string();
            if let Some(paren_close) = exp.find(')') {
                let val = exp[paren_open + 1..paren_close].trim().to_string();
                return (feat, val);
            }
        }
    }
    ("ml_feature_attribution".to_string(), exp.to_string())
}

/// Production Inference Engine Placeholder.
pub struct UnconfiguredProductionInferenceEngine;

impl InferenceEngine for UnconfiguredProductionInferenceEngine {
    fn predict(&self, _context: &ThreatContext) -> Result<InferenceOutput, InferenceError> {
        Err(InferenceError::EngineNotConfigured(
            "Production ML model adapter not configured.".into(),
        ))
    }

    fn metadata(&self) -> ModelMetadata {
        ModelMetadata::default()
    }
}

/// Test/Fixture-Only Mock Inference Engine.
pub struct MockInferenceEngine;

impl InferenceEngine for MockInferenceEngine {
    fn predict(&self, context: &ThreatContext) -> Result<InferenceOutput, InferenceError> {
        let is_malicious = context.src_bytes > 5000 || context.duration_sec > 100.0;
        let (category, confidence, severity) = if is_malicious {
            (
                ThreatCategory::Exploitation,
                Confidence::new(0.85),
                Severity::High,
            )
        } else {
            (ThreatCategory::Normal, Confidence::new(0.99), Severity::Low)
        };

        let evidence = if is_malicious {
            vec![Evidence {
                id: "EV-MOCK-001".into(),
                feature_name: "src_bytes".into(),
                observed_value: context.src_bytes.to_string(),
                importance_weight: 0.45,
                direction: EvidenceDirection::IncreasedRisk,
                source: EvidenceSource::TelemetryContext,
            }]
        } else {
            vec![]
        };

        Ok(InferenceOutput {
            is_malicious,
            classification: ThreatClassification {
                category,
                family_name: if is_malicious {
                    Some("Fixture Attack Pattern".into())
                } else {
                    None
                },
            },
            confidence,
            suggested_severity: severity,
            evidence,
            metadata: self.metadata(),
            execution_mode: ExecutionMode::MockSkeleton,
        })
    }

    fn metadata(&self) -> ModelMetadata {
        ModelMetadata {
            model_id: "drishti-mock-fixture".into(),
            model_version: "MOCK-CH0-TEST-ONLY".into(),
            schema_version: "1.0.0-FIXTURE".into(),
            preprocessing_version: "1.0.0-FIXTURE".into(),
            label_mapping_version: "1.0.0-FIXTURE".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_python_response_deserialization() {
        let json_data = r#"{
            "schema_version": "1.0.0",
            "model_id": "drishti-sota-ensemble",
            "model_version": "SOTA-MAX-v4.0",
            "is_malicious": true,
            "threat_classification": "Exploitation",
            "confidence_score": 0.85,
            "risk_level": "High",
            "explanation": ["High src_bytes (10500.00) strongly influenced prediction."]
        }"#;

        let resp: PythonInferenceResponse = serde_json::from_str(json_data).unwrap();
        assert_eq!(resp.is_malicious, Some(true));
        assert_eq!(resp.confidence_score, Some(0.85));
    }

    #[test]
    fn test_feature_parsing() {
        let (feat, val) =
            parse_feature_and_val("High bytes_per_packet_src (210.00) strongly influenced...");
        assert_eq!(feat, "bytes_per_packet_src");
        assert_eq!(val, "210.00");
    }

    #[test]
    fn test_python_adapter_invocation_with_real_model() {
        if let Ok(adapter) = PythonModelAdapter::new() {
            let context = ThreatContext {
                protocol: "udp".into(),
                src_ip: Some("192.168.1.100".into()),
                dst_ip: Some("10.0.0.1".into()),
                src_port: Some(12345),
                dst_port: Some(53),
                duration_sec: 150.0,
                src_bytes: 10500,
                dst_bytes: 500,
                src_pkts: 50,
                dst_pkts: 5,
            };

            let res = adapter.predict(&context);
            assert!(
                res.is_ok(),
                "Real Python ML inference failed: {:?}",
                res.err()
            );
            let output = res.unwrap();
            assert_eq!(output.execution_mode, ExecutionMode::Production);
            assert!(output.is_malicious);
        }
    }
}
