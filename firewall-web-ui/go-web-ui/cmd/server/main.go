package main

import (
	"log"
	"net/http"
	"time"

	"github.com/gin-gonic/gin"
)

// Data structures that match the Rust implementation
type NetworkInterface struct {
	Status      string   `json:"status"`
	Name        string   `json:"name"`
	Members     []string `json:"members"`
	IPNetmask   string   `json:"ip_netmask"`
	Type        string   `json:"type"`
	Access      string   `json:"access"`
}

type FirewallPolicy struct {
	ID                  uint   `json:"id"`
	Name                string `json:"name"`
	IncomingInterface   string `json:"incoming_interface"`
	OutgoingInterface   string `json:"outgoing_interface"`
	Source              string `json:"source"`
	Destination         string `json:"destination"`
	Schedule            string `json:"schedule"`
	Service             string `json:"service"`
	Action              string `json:"action"`
}

type Session struct {
	Source          string    `json:"source"`
	Destination     string    `json:"destination"`
	Application     string    `json:"application"`
	Protocol        string    `json:"protocol"`
	SourcePort      uint16    `json:"source_port"`
	DestinationPort uint16    `json:"destination_port"`
	Bytes           uint64    `json:"bytes"`
	Policy          string    `json:"policy"`
	Timestamp       time.Time `json:"timestamp"`
}

// Mock data for demonstration
var (
	interfaces = []NetworkInterface{
		{
			Status:    "UP",
			Name:      "eth0",
			Members:   []string{},
			IPNetmask: "192.168.1.100/24",
			Type:      "ethernet",
			Access:    "public",
		},
		{
			Status:    "UP",
			Name:      "eth1",
			Members:   []string{},
			IPNetmask: "10.0.0.1/24",
			Type:      "ethernet",
			Access:    "private",
		},
		{
			Status:    "DOWN",
			Name:      "wlan0",
			Members:   []string{},
			IPNetmask: "",
			Type:      "wireless",
			Access:    "wireless",
		},
	}

	policies = []FirewallPolicy{
		{
			ID:                  1,
			Name:                "Allow HTTP",
			IncomingInterface:   "eth0",
			OutgoingInterface:   "eth1",
			Source:              "192.168.1.0/24",
			Destination:         "0.0.0.0/0",
			Schedule:            "",
			Service:             "HTTP",
			Action:              "ACCEPT",
		},
		{
			ID:                  2,
			Name:                "Block FTP",
			IncomingInterface:   "eth1",
			OutgoingInterface:   "eth0",
			Source:              "0.0.0.0/0",
			Destination:         "192.168.1.0/24",
			Schedule:            "",
			Service:             "FTP",
			Action:              "DROP",
		},
	}

	sessions = []Session{
		{
			Source:          "192.168.1.100",
			Destination:     "8.8.8.8",
			Application:     "web-browser",
			Protocol:        "TCP",
			SourcePort:      54321,
			DestinationPort: 80,
			Bytes:           10240,
			Policy:          "Allow HTTP",
			Timestamp:       time.Now().Add(-10 * time.Minute),
		},
		{
			Source:          "10.0.0.50",
			Destination:     "172.16.0.10",
			Application:     "ssh-client",
			Protocol:        "TCP",
			SourcePort:      49152,
			DestinationPort: 22,
			Bytes:           2048,
			Policy:          "Allow SSH",
			Timestamp:       time.Now().Add(-5 * time.Minute),
		},
	}
)

func main() {
	gin.SetMode(gin.ReleaseMode)
	r := gin.Default()

	// Serve static files
	r.Static("/static", "./web/static")
	r.LoadHTMLGlob("web/templates/*")

	// Routes
	r.GET("/", func(c *gin.Context) {
		c.HTML(http.StatusOK, "dashboard.html", gin.H{
			"title": "Firewall Dashboard",
		})
	})

	r.GET("/dashboard", func(c *gin.Context) {
		c.HTML(http.StatusOK, "dashboard.html", gin.H{
			"title": "Firewall Dashboard",
		})
	})

	r.GET("/interfaces", func(c *gin.Context) {
		c.HTML(http.StatusOK, "interfaces.html", gin.H{
			"title":      "Network Interfaces",
			"interfaces": interfaces,
		})
	})

	r.GET("/policies", func(c *gin.Context) {
		c.HTML(http.StatusOK, "policies.html", gin.H{
			"title":    "Firewall Policies",
			"policies": policies,
		})
	})

	r.GET("/sessions", func(c *gin.Context) {
		c.HTML(http.StatusOK, "sessions.html", gin.H{
			"title":    "Active Sessions",
			"sessions": sessions,
		})
	})

	r.GET("/add-policy", func(c *gin.Context) {
		c.HTML(http.StatusOK, "add-policy.html", gin.H{
			"title": "Add New Policy",
		})
	})

	// API endpoints
	r.GET("/api/interfaces", func(c *gin.Context) {
		c.JSON(http.StatusOK, interfaces)
	})

	r.GET("/api/policies", func(c *gin.Context) {
		c.JSON(http.StatusOK, policies)
	})

	r.GET("/api/sessions", func(c *gin.Context) {
		c.JSON(http.StatusOK, sessions)
	})

	r.POST("/api/policies", func(c *gin.Context) {
		var policy FirewallPolicy
		if err := c.ShouldBindJSON(&policy); err != nil {
			c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}

		// In a real implementation, this would call the Rust firewall controller
		policy.ID = uint(len(policies) + 1)
		policies = append(policies, policy)

		c.JSON(http.StatusOK, policy)
	})

	// In a real implementation, this would communicate with the Rust firewall controller
	r.POST("/api/apply-policy/:id", func(c *gin.Context) {
		id := c.Param("id")
		// This would call the Rust service to apply the policy via iptables
		c.JSON(http.StatusOK, gin.H{
			"message": "Policy " + id + " applied successfully",
		})
	})

	log.Println("Firewall Web UI server starting on :8080")
	r.Run(":8080")
}