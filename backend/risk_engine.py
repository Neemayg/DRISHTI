import uuid
import datetime

class DeterministicRiskEngine:
    @staticmethod
    def process(raw_log: dict, prediction: dict) -> dict:
        """
        Combines the raw log and model prediction into a normalized Security Decision Record.
        """
        timestamp = raw_log.get("timestamp", datetime.datetime.utcnow().isoformat() + "Z")
        # inference.py returns: {"threat": {"is_malicious": True, "classification": "..."}}
        threat_data = prediction.get("threat", {})
        is_malicious = threat_data.get("is_malicious", False)
        classification = threat_data.get("classification", "Normal")
        
        # Calculate Risk Score (1-100) based on confidence and classification
        confidence = prediction.get("confidence_score", 0.0)
        risk_level = prediction.get("severity", "Low").capitalize()
        
        base_score = 50 if is_malicious else 10
        if classification in ["DDoS", "Botnet/Backdoor"]:
            base_score += 20
        elif classification == "Exploitation":
            base_score += 30
        
        risk_score = min(100, int(base_score + (confidence * 20)))
        
        # Build Evidence array
        evidence = []
        if "source_ip" in raw_log:
            evidence.append({
                "id": uuid.uuid4().hex[:8],
                "source": raw_log.get("sensor", "network"),
                "timestamp": timestamp,
                "field": "source_ip",
                "observedValue": raw_log["source_ip"],
                "significance": "Origin of anomalous behavior" if is_malicious else "Source of traffic"
            })
            
        if "destination_port" in raw_log:
             evidence.append({
                "id": uuid.uuid4().hex[:8],
                "source": raw_log.get("sensor", "network"),
                "timestamp": timestamp,
                "field": "destination_port",
                "observedValue": raw_log["destination_port"],
                "significance": "Targeted service port"
            })
            
        # Add explanation from model
        explanation_summary = "Behavior is inconsistent with the expected traffic pattern." if is_malicious else "Traffic matches baseline enterprise patterns."
        
        # Recommendation
        if is_malicious:
            rec = {
                "action": f"Investigate or block {raw_log.get('source_ip')}",
                "rationale": "High risk malicious pattern detected by ML engine.",
                "urgency": "critical" if risk_level == "High" else "high"
            }
        else:
            rec = {
                "action": "Continue monitoring",
                "rationale": "No immediate threat detected.",
                "urgency": "low"
            }
            
        raw_factors = prediction.get("explanation", [])
        if isinstance(raw_factors, str):
            factors = [raw_factors]
        else:
            factors = raw_factors

        return {
            "id": f"inc-{uuid.uuid4().hex[:8]}",
            "timestamp": timestamp,
            "threat": {
                "isMalicious": is_malicious,
                "classification": classification,
                "riskLevel": risk_level,
                "riskScore": risk_score,
                "confidence": confidence
            },
            "context": {
                "source": raw_log.get("source_ip"),
                "destination": raw_log.get("destination_ip"),
                "protocol": raw_log.get("protocol")
            },
            "evidence": evidence,
            "explanation": {
                "summary": explanation_summary,
                "factors": factors
            },
            "recommendation": rec,
            "decision": {
                "status": "pending"
            },
            "model": {
                "name": prediction.get("model_version", "SOTA"),
                "version": prediction.get("model_version", "v4.0")
            },
            "raw_log_id": raw_log.get("event_id")
        }
