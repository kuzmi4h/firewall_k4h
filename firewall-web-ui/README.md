# Linux Firewall with Web Interface

A comprehensive firewall management system with a web interface, built with Rust for the firewall controller and Go for the web interface.

## Architecture

- **Rust Firewall Controller**: Handles iptables/nftables rules, network interfaces, and session tracking
- **Go Web Interface**: Provides a user-friendly web interface to manage firewall policies
- **Communication**: REST API communication between the web interface and firewall controller

## Features

### Web Interface Pages
1. **Dashboard**: Overview of firewall status, interfaces, policies, and sessions
2. **Interfaces**: View and manage network interfaces
   - Status, name, members, IP/Netmask, type, access
3. **Policies**: Manage firewall rules
   - Name, incoming/outgoing interfaces, source/destination, schedule, service, action
4. **Add Policy**: Form to create new firewall policies
5. **Sessions**: Monitor active network connections
   - Source, destination, application, protocol, ports, bytes, policy

### Firewall Controller
- Network interface management
- Policy creation and application
- Session tracking
- Integration with iptables/nftables

## Project Structure

```
firewall-web-ui/
├── rust-firewall/          # Rust firewall controller
│   ├── src/
│   │   └── main.rs
│   └── Cargo.toml
└── go-web-ui/              # Go web interface
    ├── cmd/
    │   └── server/
    │       └── main.go
    ├── web/
    │   ├── templates/      # HTML templates
    │   └── static/         # CSS, JS files
    └── go.mod
```

## How to Run

### Rust Firewall Controller
```bash
cd rust-firewall
cargo run
```

### Go Web Interface
```bash
cd go-web-ui
go mod tidy
go run cmd/server/main.go
```

The web interface will be available at `http://localhost:8080`

## Implementation Details

The Rust firewall controller provides:
- Network interface detection and management
- Policy creation and application via iptables
- Session tracking and monitoring
- Data structures that match the web interface requirements

The Go web interface provides:
- A responsive web UI using Bootstrap
- REST API endpoints to communicate with the firewall controller
- All requested pages with appropriate data tables and forms
- Real-time monitoring capabilities

## Security Considerations

- The application requires root privileges to modify iptables rules
- Input validation should be implemented in production
- Authentication and authorization mechanisms would be needed for production use
- Communication between components should be secured in production

## Future Enhancements

- Integration with nftables as an alternative to iptables
- Real-time session monitoring with WebSocket updates
- Policy scheduling and time-based rules
- Advanced filtering and search capabilities
- User authentication and role-based access control
- Logging and audit trails