#!/bin/bash
# Rust gRPC 엔진 백그라운드 실행
./rust_engine &

# 🎯 uv run을 통해 가상환경에 설치된 uvicorn으로 FastAPI 실행
uv run uvicorn main:app --host 0.0.0.0 --port 8000