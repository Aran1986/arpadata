# ArpaData - AI Code Generation Factory

Enterprise-grade code generation system with real-time validation.

## Features

- 🚀 Local AI via LM Studio
- ✅ Real-time code validation (syntax + runtime)
- 📊 Quality scoring system
- 🔄 Async job processing
- 📦 ZIP export with metadata
- 🎯 Multi-language support
- 🗄️ Database ready (SQLite/PostgreSQL/MySQL)

## Quick Start
```powershell
# Setup
.\scripts\setup.ps1

# Build
cargo build --release

# Run
.\start.bat
```

## Requirements

- Rust 1.70+
- LM Studio on localhost:1234
- Python 3.8+ (for validation)
- Node.js 16+ (for JS validation)

## API Endpoints

- `POST /generate` - Generate code
- `GET /generate/status/{id}` - Job status
- `GET /generate/download/{id}` - Download ZIP
- `GET /lm_studio/status` - Check connection
- `POST /chat` - Chat with AI

## Configuration

Edit `.env` file:
```env
DATABASE_URL=sqlite://data/factory.db
LM_STUDIO_URL=http://localhost:1234
PORT=5001
QUALITY_THRESHOLD=0.70
```

## Architecture
```
src/
├── api/         # REST API
├── clients/     # LM Studio client
├── core/        # Types & errors
├── database/    # Repositories
├── generators/  # Code generation
└── validators/  # Code validation
```

## Development
```powershell
# Run tests
cargo test

# Format code
cargo fmt

# Lint
cargo clippy

# Dev mode
.\start_dev.bat
```

Copyright © 2025 ArpaData. All Rights Reserved.
