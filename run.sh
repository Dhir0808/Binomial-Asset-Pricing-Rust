#!/bin/bash

# Quant Dashboard - One-Click Run Script
# Usage: ./run.sh

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
BACKEND_PORT=3000
FRONTEND_PORT=8080
BACKEND_PID_FILE=".backend.pid"

# Cleanup function
cleanup() {
    echo -e "\n${YELLOW}Shutting down...${NC}"
    
    # Kill backend server
    if [ -f "$BACKEND_PID_FILE" ]; then
        BACKEND_PID=$(cat "$BACKEND_PID_FILE")
        if kill -0 "$BACKEND_PID" 2>/dev/null; then
            echo -e "${BLUE}Stopping backend server (PID: $BACKEND_PID)...${NC}"
            kill "$BACKEND_PID" 2>/dev/null || true
            wait "$BACKEND_PID" 2>/dev/null || true
        fi
        rm -f "$BACKEND_PID_FILE"
    fi
    
    # Kill frontend server (current process group)
    echo -e "${BLUE}Stopping frontend server...${NC}"
    
    echo -e "${GREEN}Cleanup complete. Goodbye!${NC}"
    exit 0
}

# Set up trap for Ctrl+C
trap cleanup SIGINT SIGTERM

echo -e "${BLUE}╔════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║         Quant Dashboard - Startup Script              ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════╝${NC}"
echo ""

# Check prerequisites
echo -e "${YELLOW}[1/7] Checking prerequisites...${NC}"

# Check Rust
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}Error: Rust/Cargo not found. Install from https://rustup.rs/${NC}"
    exit 1
fi
echo -e "${GREEN}  ✓ Rust/Cargo found${NC}"

# Check wasm32-unknown-unknown target
if ! rustup target list | grep -q "wasm32-unknown-unknown (installed)"; then
    echo -e "${YELLOW}  ⚠ wasm32-unknown-unknown target not installed${NC}"
    echo -e "${BLUE}    Installing wasm32-unknown-unknown...${NC}"
    rustup target add wasm32-unknown-unknown
    echo -e "${GREEN}  ✓ wasm32-unknown-unknown installed${NC}"
else
    echo -e "${GREEN}  ✓ wasm32-unknown-unknown target installed${NC}"
fi

# Check wasm-bindgen-cli
if ! command -v wasm-bindgen &> /dev/null; then
    echo -e "${YELLOW}  ⚠ wasm-bindgen-cli not installed${NC}"
    echo -e "${BLUE}    Installing wasm-bindgen-cli (this may take a few minutes)...${NC}"
    cargo install wasm-bindgen-cli
    echo -e "${GREEN}  ✓ wasm-bindgen-cli installed${NC}"
else
    echo -e "${GREEN}  ✓ wasm-bindgen-cli found${NC}"
fi

# Check for frontend server
FRONTEND_SERVER=""
if command -v miniserve &> /dev/null; then
    FRONTEND_SERVER="miniserve"
    echo -e "${GREEN}  ✓ miniserve found (preferred)${NC}"
elif command -v python3 &> /dev/null; then
    FRONTEND_SERVER="python3"
    echo -e "${GREEN}  ✓ python3 found (fallback)${NC}"
else
    echo -e "${RED}Error: No frontend server available. Install miniserve or python3.${NC}"
    echo -e "${YELLOW}  Install miniserve: cargo install miniserve${NC}"
    exit 1
fi

echo ""

# Build backend
echo -e "${YELLOW}[2/7] Building backend...${NC}"
cargo build --package quant-server --release
echo -e "${GREEN}  ✓ Backend built successfully${NC}"
echo ""

# Start backend
echo -e "${YELLOW}[3/7] Starting backend server...${NC}"
cargo run --package quant-server --release &> backend.log &
BACKEND_PID=$!
echo "$BACKEND_PID" > "$BACKEND_PID_FILE"
echo -e "${GREEN}  ✓ Backend started (PID: $BACKEND_PID)${NC}"
echo -e "${BLUE}    Backend running on http://localhost:$BACKEND_PORT${NC}"
echo -e "${BLUE}    Logs: backend.log${NC}"

# Wait for backend to be ready
echo -e "${YELLOW}    Waiting for backend to be ready...${NC}"
for i in {1..30}; do
    if curl -s http://localhost:$BACKEND_PORT/health > /dev/null 2>&1; then
        echo -e "${GREEN}  ✓ Backend is ready!${NC}"
        break
    fi
    if [ $i -eq 30 ]; then
        echo -e "${RED}Error: Backend failed to start. Check backend.log${NC}"
        cleanup
        exit 1
    fi
    sleep 0.5
done
echo ""

# Build frontend
echo -e "${YELLOW}[4/7] Building frontend (WASM)...${NC}"
cd quant-frontend
if [ ! -x build.sh ]; then
    chmod +x build.sh
fi
./build.sh
cd ..
echo -e "${GREEN}  ✓ Frontend built successfully${NC}"
echo ""

# Check if frontend was built
if [ ! -f "quant-frontend/public/pkg/quant_frontend.js" ]; then
    echo -e "${RED}Error: Frontend build failed. Check for errors above.${NC}"
    cleanup
    exit 1
fi

# Start frontend server
echo -e "${YELLOW}[5/7] Starting frontend server...${NC}"
cd quant-frontend/public

if [ "$FRONTEND_SERVER" = "miniserve" ]; then
    echo -e "${BLUE}    Using miniserve...${NC}"
    miniserve . --port $FRONTEND_PORT --index index.html &> ../../frontend.log &
    FRONTEND_PID=$!
    echo -e "${GREEN}  ✓ Frontend server started (PID: $FRONTEND_PID)${NC}"
else
    echo -e "${BLUE}    Using python3 http.server...${NC}"
    python3 -m http.server $FRONTEND_PORT &> ../../frontend.log &
    FRONTEND_PID=$!
    echo -e "${GREEN}  ✓ Frontend server started (PID: $FRONTEND_PID)${NC}"
fi

cd ../..
echo -e "${BLUE}    Frontend serving on http://localhost:$FRONTEND_PORT${NC}"
echo -e "${BLUE}    Logs: frontend.log${NC}"

# Wait for frontend to be ready
echo -e "${YELLOW}    Waiting for frontend to be ready...${NC}"
for i in {1..20}; do
    if curl -s http://localhost:$FRONTEND_PORT > /dev/null 2>&1; then
        echo -e "${GREEN}  ✓ Frontend is ready!${NC}"
        break
    fi
    if [ $i -eq 20 ]; then
        echo -e "${RED}Error: Frontend failed to start. Check frontend.log${NC}"
        cleanup
        exit 1
    fi
    sleep 0.5
done
echo ""

# Open browser
echo -e "${YELLOW}[6/7] Opening browser...${NC}"
DASHBOARD_URL="http://localhost:$FRONTEND_PORT"

if command -v open &> /dev/null; then
    # macOS
    open "$DASHBOARD_URL"
    echo -e "${GREEN}  ✓ Browser opened (macOS)${NC}"
elif command -v xdg-open &> /dev/null; then
    # Linux
    xdg-open "$DASHBOARD_URL"
    echo -e "${GREEN}  ✓ Browser opened (Linux)${NC}"
elif command -v start &> /dev/null; then
    # Windows (Git Bash)
    start "$DASHBOARD_URL"
    echo -e "${GREEN}  ✓ Browser opened (Windows)${NC}"
else
    echo -e "${YELLOW}  ⚠ Could not open browser automatically${NC}"
    echo -e "${BLUE}    Please open: $DASHBOARD_URL${NC}"
fi
echo ""

# All done!
echo -e "${GREEN}[7/7] All systems operational!${NC}"
echo ""
echo -e "${BLUE}╔════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║              🚀 Dashboard is Ready! 🚀                 ║${NC}"
echo -e "${BLUE}╠════════════════════════════════════════════════════════╣${NC}"
echo -e "${BLUE}║                                                        ║${NC}"
echo -e "${BLUE}║  Dashboard:  ${GREEN}http://localhost:$FRONTEND_PORT${BLUE}                    ║${NC}"
echo -e "${BLUE}║  Backend:    ${GREEN}http://localhost:$BACKEND_PORT${BLUE}                     ║${NC}"
echo -e "${BLUE}║                                                        ║${NC}"
echo -e "${BLUE}║  Press ${YELLOW}Ctrl+C${BLUE} to stop all servers and exit         ║${NC}"
echo -e "${BLUE}║                                                        ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "${YELLOW}Logs:${NC}"
echo -e "  ${BLUE}Backend:  tail -f backend.log${NC}"
echo -e "  ${BLUE}Frontend: tail -f frontend.log${NC}"
echo ""

# Keep script running
wait

