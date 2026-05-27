# ==========================================
# 1. Rust 빌드 스테이지
# ==========================================
FROM rust:1.95-slim as builder
RUN apt-get update && apt-get install -y protobuf-compiler

WORKDIR /usr/src/app

COPY ./proto ./proto
COPY ./rust-engine ./rust-engine

WORKDIR /usr/src/app/rust-engine

ENV SQLX_OFFLINE=true
RUN cargo build --release

# ==========================================
# 2. Python + uv 실행 스테이지
# ==========================================
FROM python:3.12-slim
WORKDIR /app

COPY --from=ghcr.io/astral-sh/uv:latest /uv /uvx /bin/

# Rust 컴파일된 실행 파일 복사
COPY --from=builder /usr/src/app/rust-engine/target/release/rust-engine /app/rust_engine

COPY ./python-gateway/pyproject.toml ./python-gateway/uv.lock ./

# --frozen: uv.lock 파일을 기준으로 정확한 버전을 설치합니다.
# --no-dev: 개발용 패키지(테스트 라이브러리 등)는 제외하고 설치합니다.
RUN uv sync --frozen --no-dev

# 나머지 파이썬 소스 코드 복사 (이 부분이 바뀌어도 위 패키지 설치 레이어는 캐시로 즉시 넘어갑니다)
COPY ./python-gateway .

# 실행 스크립트 복사 및 권한 부여
COPY start.sh .
RUN chmod +x start.sh

# FastAPI 포트 노출
EXPOSE 8000

# 시작 스크립트 실행
CMD ["./start.sh"]