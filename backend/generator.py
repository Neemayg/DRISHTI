import random
import uuid
import datetime
import time
from typing import Dict, Any, List

class SyntheticLogGenerator:
    def __init__(self):
        self.scenario = "NORMAL"
        self.is_running = False
        self.rate_per_sec = 1
        
        # Internal IP pools
        self.internal_subnets = ["10.24.10.", "10.24.18.", "192.168.100."]
        self.external_subnets = ["203.0.113.", "198.51.100.", "45.33.22."]
        
    def _random_ip(self, internal=True) -> str:
        prefix = random.choice(self.internal_subnets if internal else self.external_subnets)
        return f"{prefix}{random.randint(1, 254)}"

    def _generate_normal(self) -> Dict[str, Any]:
        """Normal enterprise traffic."""
        protocol = random.choice(["tcp", "tcp", "udp"])
        is_web = random.random() > 0.3
        src_port = random.randint(1024, 65535)
        dst_port = 443 if is_web else random.choice([53, 80, 8080, 3306])
        
        src_pkts = random.randint(2, 50)
        dst_pkts = random.randint(2, 100)
        
        return {
            "protocol": protocol,
            "duration_sec": round(random.uniform(0.01, 5.0), 3),
            "src_bytes": src_pkts * random.randint(64, 512),
            "dst_bytes": dst_pkts * random.randint(128, 1500),
            "src_pkts": src_pkts,
            "dst_pkts": dst_pkts,
            "source_ip": self._random_ip(internal=True),
            "destination_ip": self._random_ip(internal=False) if is_web else self._random_ip(internal=True),
            "source_port": src_port,
            "destination_port": dst_port,
        }

    def _generate_ddos(self) -> Dict[str, Any]:
        """DDoS traffic: UDP floods or high packet rate."""
        protocol = "udp"
        src_pkts = random.randint(500, 5000)
        return {
            "protocol": protocol,
            "duration_sec": round(random.uniform(1.0, 10.0), 3),
            "src_bytes": src_pkts * random.randint(1000, 1500),
            "dst_bytes": random.randint(0, 100),
            "src_pkts": src_pkts,
            "dst_pkts": random.randint(0, 5),
            "source_ip": self._random_ip(internal=False),
            "destination_ip": "10.24.10.10", # Target web server
            "source_port": random.randint(1024, 65535),
            "destination_port": 443,
        }
        
    def _generate_exploitation(self) -> Dict[str, Any]:
        """Exploitation: Unusual packet sizes, specific ports."""
        return {
            "protocol": "tcp",
            "duration_sec": round(random.uniform(0.01, 0.5), 3),
            "src_bytes": random.randint(1000, 5000),
            "dst_bytes": random.randint(100, 500),
            "src_pkts": random.randint(10, 50),
            "dst_pkts": random.randint(2, 10),
            "source_ip": self._random_ip(internal=False),
            "destination_ip": self._random_ip(internal=True),
            "source_port": random.randint(1024, 65535),
            "destination_port": random.choice([445, 3389, 22, 80]),
        }

    def _generate_brute_force(self) -> Dict[str, Any]:
        """Credential attack: Repeated small flows."""
        return {
            "protocol": "tcp",
            "duration_sec": round(random.uniform(0.01, 0.1), 3),
            "src_bytes": random.randint(100, 300),
            "dst_bytes": random.randint(100, 300),
            "src_pkts": random.randint(2, 5),
            "dst_pkts": random.randint(2, 5),
            "source_ip": "203.0.113.44", # Attacker IP is static
            "destination_ip": "10.24.18.51", # Target IP
            "source_port": random.randint(1024, 65535),
            "destination_port": 22,
        }

    def _generate_reconnaissance(self) -> Dict[str, Any]:
        """Port scanning."""
        return {
            "protocol": "tcp",
            "duration_sec": round(random.uniform(0.001, 0.01), 3),
            "src_bytes": 60,
            "dst_bytes": 0,
            "src_pkts": 1,
            "dst_pkts": 0,
            "source_ip": "198.51.100.99",
            "destination_ip": "10.24.10.20",
            "source_port": random.randint(1024, 65535),
            "destination_port": random.randint(1, 1024),
        }

    def generate_event(self) -> Dict[str, Any]:
        if self.scenario == "DDOS":
            data = self._generate_ddos() if random.random() > 0.2 else self._generate_normal()
        elif self.scenario == "EXPLOITATION":
            data = self._generate_exploitation() if random.random() > 0.3 else self._generate_normal()
        elif self.scenario == "BRUTE_FORCE":
            data = self._generate_brute_force() if random.random() > 0.1 else self._generate_normal()
        elif self.scenario == "RECONNAISSANCE":
            data = self._generate_reconnaissance() if random.random() > 0.1 else self._generate_normal()
        else:
            data = self._generate_normal()
            
        # Add IBM-style metadata wrapper
        event = {
            "timestamp": datetime.datetime.utcnow().isoformat() + "Z",
            "event_id": f"evt-{uuid.uuid4().hex[:8]}",
            "status": "allowed",
            "sensor": "IBM-Network-Sensor-01",
            "company": "IBM",
            "scenario_intent": self.scenario, # Internal tracking only
            **data
        }
        
        return event

# Global singleton
log_generator = SyntheticLogGenerator()
