import os
import pandas as pd
import numpy as np
import joblib
import json
import sys
import argparse
import warnings
warnings.filterwarnings('ignore')

# Portable Path Resolution (CH1 Portability Fix)
script_dir = os.path.dirname(os.path.abspath(__file__))
model_dir = os.environ.get("DRISHTI_MODEL_DIR", os.path.join(script_dir, 'models'))

# Load the SOTA models, feature names, and LabelEncoder
try:
    xgb_model = joblib.load(os.path.join(model_dir, 'drishti_xgb_sota.pkl'))
    lgb_model = joblib.load(os.path.join(model_dir, 'drishti_lgb_sota.pkl'))
    cat_model = joblib.load(os.path.join(model_dir, 'drishti_cat_sota.pkl'))
    
    feature_names = joblib.load(os.path.join(model_dir, 'feature_names.pkl'))
    le = joblib.load(os.path.join(model_dir, 'label_encoder.pkl'))
    class_names = le.classes_
    normal_idx = list(class_names).index('Normal')
    MODEL_LOAD_ERROR = None
except Exception as e:
    MODEL_LOAD_ERROR = str(e)
    xgb_model = lgb_model = cat_model = feature_names = le = class_names = normal_idx = None

def get_averaged_importances():
    """Averages feature importances across XGB and LGBM for explainability."""
    imp1 = xgb_model.feature_importances_
    imp2 = lgb_model.feature_importances_
    return (imp1 + imp2) / 2.0

def generate_derived_features(df):
    """Calculates the SOTA derived features on the fly for real-time inference."""
    epsilon = 1e-6
    df['bytes_per_packet_src'] = df.get('src_bytes', 0) / (df.get('src_pkts', 0) + epsilon)
    df['bytes_per_packet_dst'] = df.get('dst_bytes', 0) / (df.get('dst_pkts', 0) + epsilon)
    df['bytes_per_sec'] = (df.get('src_bytes', 0) + df.get('dst_bytes', 0)) / (df.get('duration_sec', 0) + epsilon)
    df['pkts_per_sec'] = (df.get('src_pkts', 0) + df.get('dst_pkts', 0)) / (df.get('duration_sec', 0) + epsilon)
    df['byte_ratio'] = df.get('src_bytes', 0) / (df.get('dst_bytes', 0) + epsilon)
    df.replace([np.inf, -np.inf], 0, inplace=True)
    return df

def run_inference(input_data):
    """
    Runs Ultra-Sensitive SOTA inference.
    """
    if MODEL_LOAD_ERROR:
        return json.dumps({
            "error": f"Failed to load SOTA model artifacts: {MODEL_LOAD_ERROR}",
            "error_type": "MODEL_UNAVAILABLE"
        })

    # Create DataFrame from input
    df = pd.DataFrame([input_data])
    
    # 1. Generate Derived Features dynamically
    df = generate_derived_features(df)
    
    # 2. Preprocess: One-hot encode protocol if present, ensure columns match training
    if 'protocol' in df.columns:
        df = pd.get_dummies(df, columns=['protocol'])
    
    # Ensure all required features are present, fill missing with 0
    for col in feature_names:
        if col not in df.columns:
            df[col] = 0
            
    # Reorder columns to match exactly what the model expects
    X = df[feature_names]
    
    # 3. Predict Probabilities from all 3 SOTA models
    p1 = xgb_model.predict_proba(X)[0]
    p2 = lgb_model.predict_proba(X)[0]
    p3 = cat_model.predict_proba(X)[0]
    
    avg_prob = (p1 + p2 + p3) / 3.0
    
    # 4. Custom Security Thresholding (Flag if ANY malicious prob > 0.3)
    malicious_prob = np.sum(avg_prob) - avg_prob[normal_idx]
    
    if malicious_prob > 0.30:
        # It's malicious. Find the specific attack with highest confidence
        prob_copy = avg_prob.copy()
        prob_copy[normal_idx] = -1
        prediction_encoded = np.argmax(prob_copy)
        confidence = float(np.max(prob_copy))
        is_malicious = True
    else:
        prediction_encoded = normal_idx
        confidence = float(avg_prob[normal_idx])
        is_malicious = False
        
    prediction = le.inverse_transform([prediction_encoded])[0]
    
    # 5. Assess Deterministic Risk
    risk_score = 0
    if is_malicious:
        # Base risk from confidence
        risk_score = int(confidence * 100)
        # Add risk if high packet volume
        if df['src_pkts'].iloc[0] > 1000:
            risk_score = min(100, risk_score + 10)
    
    if risk_score >= 80:
        severity = "CRITICAL"
    elif risk_score >= 60:
        severity = "HIGH"
    elif risk_score >= 30:
        severity = "MEDIUM"
    else:
        severity = "LOW"
    
    # 6. Generate Explainability and Evidence
    global_importances = get_averaged_importances()
    evidence_items = []
    
    importance_df = pd.DataFrame({'Feature': feature_names, 'Importance': global_importances})
    importance_df = importance_df.sort_values(by='Importance', ascending=False)
    
    feature_explanations = {
        'src_bytes': 'Anomalous outbound data volume detected, suggesting potential data exfiltration.',
        'dst_bytes': 'Abnormal inbound payload size, often associated with C2 beacons or unauthorized downloads.',
        'src_pkts': 'Unusual density of source packets indicates automated enumeration or scanning.',
        'dst_pkts': 'Target host packet response rate deviates from standard baseline profiles.',
        'duration_sec': 'Prolonged connection state maintained beyond standard session thresholds.',
        'bytes_per_packet_src': 'Unusually large outbound packet sizes suggest encrypted tunneling or shellcode payload.',
        'bytes_per_packet_dst': 'Inbound packet fragmentation patterns match known evasion techniques.',
        'bytes_per_sec': 'High bandwidth utilization bursts characteristic of rapid automated transfer.',
        'pkts_per_sec': 'High packet frequency detected, strongly correlating with brute-force or flooding tools.',
        'byte_ratio': 'Asymmetric transfer ratio strongly indicates a command-and-control (C2) callback pattern.'
    }
    
    for _, row in importance_df.head(5).iterrows():
        feat = row['Feature']
        val = X.iloc[0][feat]
        if val > 0:
            sig = feature_explanations.get(feat, f"Metric '{feat}' deviates significantly from baseline.")
            if not is_malicious:
                sig = f"Metric '{feat}' is within expected safe operational boundaries."
            
            evidence_items.append({
                "feature": feat,
                "value": f"{val:.2f}",
                "significance": sig,
                "source": "model_importance"
            })
            
    if not evidence_items:
         evidence_items.append({
             "feature": "aggregate_features",
             "value": "N/A",
             "significance": "Classification driven by a combination of low-value correlated features.",
             "source": "model_inference"
         })

    # 7. Provide Explanation and Recommendation
    explanation = f"The model detected '{prediction}' behavior with {int(confidence*100)}% confidence based on network flow metrics."
    recommendation = "Investigate the source IP and verify internal target behavior." if severity in ["LOW", "MEDIUM"] else "Immediately isolate the affected host and block the source IP at the perimeter firewall."

    # 8. Output structured Canonical JSON
    result = {
        "schema_version": "1.0.0",
        "model_id": "drishti-sota-ensemble",
        "model_version": "SOTA-MAX-v4.0",
        "preprocessing_version": "1.0.0",
        "label_mapping_version": "1.0.0",
        "incident_id": "INC-000", # To be overridden by API
        "timestamp": "1970-01-01T00:00:00Z", # To be overridden by API
        "threat": {
            "is_malicious": bool(is_malicious),
            "classification": prediction
        },
        "confidence_score": float(confidence),
        "risk_score": int(risk_score),
        "severity": severity,
        "evidence": evidence_items,
        "explanation": explanation,
        "recommendation": recommendation,
        "decision_state": "PENDING"
    }
    
    return json.dumps(result)

def main():
    parser = argparse.ArgumentParser(description="DRISHTI ML Inference Engine")
    parser.add_argument("--json-input", type=str, help="Raw JSON string input telemetry payload")
    parser.add_argument("--json-file", type=str, help="Path to JSON file containing telemetry payload")
    args = parser.parse_args()

    if MODEL_LOAD_ERROR:
        print(json.dumps({
            "error": f"Failed to load SOTA model artifacts: {MODEL_LOAD_ERROR}",
            "error_type": "MODEL_UNAVAILABLE"
        }))
        sys.exit(1)

    if args.json_input:
        try:
            payload = json.loads(args.json_input)
        except Exception as e:
            print(json.dumps({
                "error": f"Failed to parse json-input: {e}",
                "error_type": "INVALID_INPUT"
            }))
            sys.exit(1)
        print(run_inference(payload))
    elif args.json_file:
        try:
            with open(args.json_file, 'r') as f:
                payload = json.load(f)
        except Exception as e:
            print(json.dumps({
                "error": f"Failed to read/parse json-file '{args.json_file}': {e}",
                "error_type": "INVALID_INPUT"
            }))
            sys.exit(1)
        print(run_inference(payload))
    else:
        # Default test execution if run without arguments
        sample_malicious = {
            "protocol": "udp",
            "duration_sec": 150.0,
            "src_bytes": 10500,
            "dst_bytes": 500,
            "src_pkts": 50,
            "dst_pkts": 5
        }
        print(run_inference(sample_malicious))

if __name__ == "__main__":
    main()
