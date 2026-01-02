use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use std::process::Command;
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub status: String,
    pub name: String,
    pub members: Vec<String>,
    pub ip_netmask: String,
    pub interface_type: String,
    pub access: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallPolicy {
    pub id: u32,
    pub name: String,
    pub incoming_interface: String,
    pub outgoing_interface: String,
    pub source: String,
    pub destination: String,
    pub schedule: Option<String>,
    pub service: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub source: String,
    pub destination: String,
    pub application: String,
    pub protocol: String,
    pub source_port: u16,
    pub destination_port: u16,
    pub bytes: u64,
    pub policy: String,
    pub timestamp: SystemTime,
}

pub struct FirewallController {
    interfaces: Vec<NetworkInterface>,
    policies: Vec<FirewallPolicy>,
    sessions: Vec<Session>,
}

impl FirewallController {
    pub fn new() -> Self {
        FirewallController {
            interfaces: Vec::new(),
            policies: Vec::new(),
            sessions: Vec::new(),
        }
    }

    pub fn get_interfaces(&self) -> &Vec<NetworkInterface> {
        &self.interfaces
    }

    pub fn get_policies(&self) -> &Vec<FirewallPolicy> {
        &self.policies
    }

    pub fn get_sessions(&self) -> &Vec<Session> {
        &self.sessions
    }

    pub fn add_policy(&mut self, policy: FirewallPolicy) {
        self.policies.push(policy);
    }

    pub fn apply_policy(&self, policy_id: u32) -> Result<String, String> {
        // This would interface with iptables/nftables in a real implementation
        let policy = self.policies.iter().find(|p| p.id == policy_id);
        match policy {
            Some(policy) => {
                // Example command - in real implementation would construct proper iptables rules
                let output = Command::new("iptables")
                    .args(&[
                        "-A", "FORWARD",
                        "-i", &policy.incoming_interface,
                        "-o", &policy.outgoing_interface,
                        "-s", &policy.source,
                        "-d", &policy.destination,
                        "-j", &policy.action
                    ])
                    .output();

                match output {
                    Ok(result) => {
                        if result.status.success() {
                            Ok("Policy applied successfully".to_string())
                        } else {
                            Err(String::from_utf8_lossy(&result.stderr).to_string())
                        }
                    }
                    Err(e) => Err(format!("Failed to execute iptables command: {}", e)),
                }
            },
            None => Err("Policy not found".to_string()),
        }
    }

    pub fn remove_policy(&self, policy_id: u32) -> Result<String, String> {
        // This would interface with iptables/nftables in a real implementation
        let policy = self.policies.iter().find(|p| p.id == policy_id);
        match policy {
            Some(policy) => {
                let output = Command::new("iptables")
                    .args(&[
                        "-D", "FORWARD",
                        "-i", &policy.incoming_interface,
                        "-o", &policy.outgoing_interface,
                        "-s", &policy.source,
                        "-d", &policy.destination,
                        "-j", &policy.action
                    ])
                    .output();

                match output {
                    Ok(result) => {
                        if result.status.success() {
                            Ok("Policy removed successfully".to_string())
                        } else {
                            Err(String::from_utf8_lossy(&result.stderr).to_string())
                        }
                    }
                    Err(e) => Err(format!("Failed to execute iptables command: {}", e)),
                }
            },
            None => Err("Policy not found".to_string()),
        }
    }

    pub fn get_system_interfaces(&self) -> Result<Vec<NetworkInterface>, String> {
        // Get system network interfaces using system commands
        let output = Command::new("ip")
            .args(&["addr", "show"])
            .output()
            .map_err(|e| format!("Failed to execute ip command: {}", e))?;

        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).to_string());
        }

        let output_str = String::from_utf8(output.stdout)
            .map_err(|e| format!("Failed to parse command output: {}", e))?;

        // Parse the output to extract interface information
        let mut interfaces = Vec::new();
        let lines: Vec<&str> = output_str.lines().collect();
        
        let mut current_interface: Option<NetworkInterface> = None;
        
        for line in lines {
            if line.trim().starts_with("inet") {
                if let Some(ref mut iface) = current_interface {
                    let parts: Vec<&str> = line.trim().split_whitespace().collect();
                    if parts.len() >= 2 {
                        iface.ip_netmask = parts[1].to_string();
                        iface.status = "UP".to_string(); // Simplified
                    }
                }
            } else if line.contains(": ") && line.contains("state") {
                // New interface detected
                if let Some(iface) = current_interface {
                    interfaces.push(iface);
                }
                
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    let name = parts[1].trim_end_matches(':');
                    let status = if parts.iter().any(|&p| p == "UP") { "UP" } else { "DOWN" };
                    
                    current_interface = Some(NetworkInterface {
                        status: status.to_string(),
                        name: name.to_string(),
                        members: Vec::new(),
                        ip_netmask: "".to_string(),
                        interface_type: "ethernet".to_string(), // Simplified
                        access: "public".to_string(), // Simplified
                    });
                }
            }
        }
        
        // Add the last interface if exists
        if let Some(iface) = current_interface {
            interfaces.push(iface);
        }

        Ok(interfaces)
    }

    pub fn refresh_sessions(&mut self) -> Result<(), String> {
        // In a real implementation, this would read from connection tracking
        // For now, we'll simulate some sessions
        self.sessions.clear();
        
        // Add some sample sessions for demonstration
        self.sessions.push(Session {
            source: "192.168.1.100".to_string(),
            destination: "8.8.8.8".to_string(),
            application: "web-browser".to_string(),
            protocol: "TCP".to_string(),
            source_port: 54321,
            destination_port: 80,
            bytes: 10240,
            policy: "Allow HTTP".to_string(),
            timestamp: SystemTime::now(),
        });
        
        self.sessions.push(Session {
            source: "10.0.0.50".to_string(),
            destination: "172.16.0.10".to_string(),
            application: "ssh-client".to_string(),
            protocol: "TCP".to_string(),
            source_port: 49152,
            destination_port: 22,
            bytes: 2048,
            policy: "Allow SSH".to_string(),
            timestamp: SystemTime::now(),
        });
        
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    println!("Linux Firewall Controller starting...");
    
    let mut firewall = FirewallController::new();
    
    // Get system interfaces
    match firewall.get_system_interfaces() {
        Ok(interfaces) => {
            firewall.interfaces = interfaces;
            println!("Found {} network interfaces", firewall.interfaces.len());
        },
        Err(e) => {
            eprintln!("Error getting system interfaces: {}", e);
            // Continue with empty interface list
        }
    }
    
    // Add some sample policies
    firewall.add_policy(FirewallPolicy {
        id: 1,
        name: "Allow HTTP".to_string(),
        incoming_interface: "eth0".to_string(),
        outgoing_interface: "eth1".to_string(),
        source: "192.168.1.0/24".to_string(),
        destination: "0.0.0.0/0".to_string(),
        schedule: None,
        service: "HTTP".to_string(),
        action: "ACCEPT".to_string(),
    });
    
    firewall.add_policy(FirewallPolicy {
        id: 2,
        name: "Block FTP".to_string(),
        incoming_interface: "eth1".to_string(),
        outgoing_interface: "eth0".to_string(),
        source: "0.0.0.0/0".to_string(),
        destination: "192.168.1.0/24".to_string(),
        schedule: None,
        service: "FTP".to_string(),
        action: "DROP".to_string(),
    });
    
    // Refresh sessions
    firewall.refresh_sessions().unwrap_or_else(|e| {
        eprintln!("Error refreshing sessions: {}", e);
    });
    
    println!("Firewall controller initialized with {} policies and {} sessions", 
             firewall.policies.len(), firewall.sessions.len());
    
    // In a real implementation, this would start a gRPC or HTTP API server
    // to communicate with the Go web interface
    
    // Keep the service running
    tokio::signal::ctrl_c().await?;
    println!("Received Ctrl+C, shutting down...");
    
    Ok(())
}