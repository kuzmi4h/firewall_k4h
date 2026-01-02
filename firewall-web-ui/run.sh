#!/bin/bash

# Script to run the firewall web interface
# This script starts both the Rust firewall controller and Go web interface

echo "Starting Linux Firewall with Web Interface..."

# Function to start Rust firewall controller
start_rust_controller() {
    echo "Starting Rust Firewall Controller..."
    cd /workspace/firewall-web-ui/rust-firewall
    cargo run &
    RUST_PID=$!
    echo "Rust Firewall Controller started with PID: $RUST_PID"
}

# Function to start Go web interface
start_go_web() {
    echo "Starting Go Web Interface..."
    cd /workspace/firewall-web-ui/go-web-ui
    go run cmd/server/main.go &
    GO_PID=$!
    echo "Go Web Interface started with PID: $GO_PID"
}

# Start both services
start_rust_controller
sleep 2  # Give Rust controller time to start
start_go_web

echo "Both services are running!"
echo "Go Web Interface available at: http://localhost:8080"
echo "Press Ctrl+C to stop both services"

# Function to handle cleanup on exit
cleanup() {
    echo "Stopping services..."
    kill $RUST_PID $GO_PID 2>/dev/null
    exit 0
}

# Set up signal handling
trap cleanup SIGINT SIGTERM

# Wait for both processes
wait $RUST_PID $GO_PID