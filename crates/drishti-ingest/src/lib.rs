use drishti_domain::ThreatContext;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum IngestError {
    #[error("File not found: '{0}'")]
    FileNotFound(String),
    #[error("Empty telemetry file: '{0}'")]
    EmptyFile(String),
    #[error("Unsupported file extension '.{1}' for '{0}'. DRISHTI requires JSON telemetry (.json or .jsonl).")]
    UnsupportedFormat(String, String),
    #[error("Failed to read telemetry file '{0}': {1}")]
    IoError(String, String),
    #[error("Invalid telemetry schema or JSON syntax in '{0}': {1}")]
    ParseError(String, String),
}

/// Raw Network Telemetry Payload Schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawTelemetryPayload {
    pub protocol: String,
    pub src_ip: Option<String>,
    pub dst_ip: Option<String>,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub duration_sec: f64,
    pub src_bytes: u64,
    pub dst_bytes: u64,
    pub src_pkts: u64,
    pub dst_pkts: u64,
}

impl RawTelemetryPayload {
    pub fn to_domain_context(&self) -> ThreatContext {
        ThreatContext {
            protocol: self.protocol.to_lowercase(),
            src_ip: self.src_ip.clone(),
            dst_ip: self.dst_ip.clone(),
            src_port: self.src_port,
            dst_port: self.dst_port,
            duration_sec: self.duration_sec,
            src_bytes: self.src_bytes,
            dst_bytes: self.dst_bytes,
            src_pkts: self.src_pkts,
            dst_pkts: self.dst_pkts,
        }
    }
}

/// Loads a single telemetry context object.
pub fn load_telemetry_file<P: AsRef<Path>>(path: P) -> Result<ThreatContext, IngestError> {
    let batch = load_telemetry_batch(path)?;
    batch
        .into_iter()
        .next()
        .ok_or_else(|| IngestError::EmptyFile("telemetry_file".into()))
}

/// Pre-flight validation & batch telemetry loading.
pub fn load_telemetry_batch<P: AsRef<Path>>(path: P) -> Result<Vec<ThreatContext>, IngestError> {
    let path_ref = path.as_ref();
    let display_path = path_ref.display().to_string();

    // 1. Pre-flight Existence Check
    if !path_ref.exists() {
        return Err(IngestError::FileNotFound(display_path));
    }

    // 2. Pre-flight Format/Extension Check
    if let Some(ext) = path_ref.extension() {
        let ext_str = ext.to_string_lossy().to_lowercase();
        if ext_str != "json" && ext_str != "jsonl" {
            return Err(IngestError::UnsupportedFormat(display_path, ext_str));
        }
    }

    // 3. File Read
    let content = fs::read_to_string(path_ref)
        .map_err(|e| IngestError::IoError(display_path.clone(), e.to_string()))?;

    // 4. Pre-flight Empty Content Check
    if content.trim().is_empty() {
        return Err(IngestError::EmptyFile(display_path));
    }

    // 5. Schema Validation & Parsing (Try array first, then single object)
    if let Ok(array) = serde_json::from_str::<Vec<RawTelemetryPayload>>(&content) {
        if array.is_empty() {
            return Err(IngestError::EmptyFile(display_path));
        }
        Ok(array.into_iter().map(|p| p.to_domain_context()).collect())
    } else if let Ok(single) = serde_json::from_str::<RawTelemetryPayload>(&content) {
        Ok(vec![single.to_domain_context()])
    } else {
        Err(IngestError::ParseError(
            display_path,
            "Failed to parse payload. Expected telemetry JSON object or array matching required schema ('protocol', 'duration_sec', 'src_bytes', 'dst_bytes', 'src_pkts', 'dst_pkts').".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payload_normalization() {
        let payload = RawTelemetryPayload {
            protocol: "TCP".into(),
            src_ip: Some("192.168.1.100".into()),
            dst_ip: Some("10.0.0.1".into()),
            src_port: Some(12345),
            dst_port: Some(80),
            duration_sec: 12.5,
            src_bytes: 500,
            dst_bytes: 1200,
            src_pkts: 5,
            dst_pkts: 10,
        };

        let ctx = payload.to_domain_context();
        assert_eq!(ctx.protocol, "tcp");
        assert_eq!(ctx.src_bytes, 500);
    }

    #[test]
    fn test_preflight_file_not_found() {
        let res = load_telemetry_batch("non_existent_file_xyz_99.json");
        assert!(matches!(res, Err(IngestError::FileNotFound(_))));
    }

    #[test]
    fn test_preflight_unsupported_format() {
        use std::io::Write;
        let mut tmp_file = tempfile::Builder::new().suffix(".txt").tempfile().unwrap();
        writeln!(tmp_file, "some text").unwrap();
        let res = load_telemetry_batch(tmp_file.path());
        assert!(matches!(res, Err(IngestError::UnsupportedFormat(_, _))));
    }

    #[test]
    fn test_preflight_empty_file() {
        let tmp_file = tempfile::Builder::new().suffix(".json").tempfile().unwrap();
        let res = load_telemetry_batch(tmp_file.path());
        assert!(matches!(res, Err(IngestError::EmptyFile(_))));
    }

    #[test]
    fn test_preflight_malformed_schema() {
        use std::io::Write;
        let mut tmp_file = tempfile::Builder::new().suffix(".json").tempfile().unwrap();
        writeln!(tmp_file, r#"{{"protocol": "tcp", "invalid_field": 123}}"#).unwrap();
        let res = load_telemetry_batch(tmp_file.path());
        assert!(matches!(res, Err(IngestError::ParseError(_, _))));
    }
}
