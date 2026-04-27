#!/bin/bash
# Quick run script for video walkthrough generation

set -e

cd "$(dirname "$0")"

# Load environment
if [ -f .env ]; then
    export $(cat .env | xargs)
fi

# Ensure dependencies
if ! python3 -c "import httpx" 2>/dev/null; then
    echo "Installing dependencies..."
    pip install -r requirements.txt
fi

# Run with arguments
python3 main.py "$@"
