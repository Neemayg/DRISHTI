import asyncio
from fastapi import FastAPI, Request
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
from typing import List, Dict, Any
import random

from generator import log_generator
from model_adapter import ThreatInferenceEngine
from risk_engine import DeterministicRiskEngine

app = FastAPI()

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_methods=["*"],
    allow_headers=["*"],
)

class DemoStartRequest(BaseModel):
    scenario: str
    rate: float = 1.0
    
class DecisionRequest(BaseModel):
    incidentId: str
    status: str
    timestamp: str

recent_logs: List[Dict[str, Any]] = []
active_incidents: List[Dict[str, Any]] = []

async def seed_initial_data():
    """Seed initial incidents and logs so all screens have rich data immediately on load."""
    scenarios = ["DDOS", "EXPLOITATION", "BRUTE_FORCE", "RECONNAISSANCE", "NORMAL"]
    for i in range(15):
        scen = scenarios[i % len(scenarios)]
        log_generator.scenario = scen
        raw_log = log_generator.generate_event()
        recent_logs.insert(0, raw_log)
        
        try:
            prediction = ThreatInferenceEngine.predict(raw_log)
        except Exception as e:
            prediction = {"is_malicious": False, "threat_classification": "Normal"}
            
        decision_record = DeterministicRiskEngine.process(raw_log, prediction)
        active_incidents.append(decision_record)

async def generator_loop():
    scenarios = ["DDOS", "EXPLOITATION", "BRUTE_FORCE", "RECONNAISSANCE", "NORMAL"]
    step = 0
    while log_generator.is_running:
        step += 1
        if step % 5 == 0:
            log_generator.scenario = scenarios[(step // 5) % len(scenarios)]
            
        raw_log = log_generator.generate_event()
        recent_logs.insert(0, raw_log)
        if len(recent_logs) > 60:
            recent_logs.pop()
            
        try:
            prediction = await asyncio.to_thread(ThreatInferenceEngine.predict, raw_log)
        except Exception as e:
            prediction = {"is_malicious": False, "threat_classification": "Normal"}
            
        decision_record = DeterministicRiskEngine.process(raw_log, prediction)
        is_malicious = decision_record["threat"]["isMalicious"]
        
        is_informational = not is_malicious and random.random() > 0.4
        
        if is_malicious or is_informational:
            active_incidents.insert(0, decision_record)
            if len(active_incidents) > 40:
                active_incidents.pop()
                
        await asyncio.sleep(1.2)

@app.post("/demo/start")
async def start_demo(req: DemoStartRequest):
    log_generator.scenario = req.scenario.upper()
    log_generator.rate_per_sec = req.rate
    if not log_generator.is_running:
        log_generator.is_running = True
        asyncio.create_task(generator_loop())
    return {"status": "started", "scenario": log_generator.scenario}

@app.post("/demo/stop")
async def stop_demo():
    log_generator.is_running = False
    return {"status": "stopped"}

@app.get("/logs")
async def get_logs():
    return recent_logs

@app.get("/incidents")
async def get_incidents():
    return active_incidents
    
@app.post("/decisions")
async def submit_decision(req: DecisionRequest):
    for inc in active_incidents:
        if inc["id"] == req.incidentId:
            inc["decision"]["status"] = req.status
            inc["decision"]["timestamp"] = req.timestamp
            inc["decision"]["actor"] = "Security Operator"
            break
    return {"success": True}

@app.get("/system/status")
async def get_system_status():
    return {
        "telemetry_generator": "CONNECTED" if log_generator.is_running else "READY",
        "inference_engine": "READY",
        "risk_engine": "READY",
        "decision_engine": "READY",
        "model_version": "SOTA-MAX-v4.0"
    }

@app.on_event("startup")
async def startup_event():
    await seed_initial_data()
    log_generator.is_running = True
    asyncio.create_task(generator_loop())

if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8000)
