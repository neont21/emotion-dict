from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from app.core.server import lifespan
from app.api.emotion import router as emotion_router
import os

app = FastAPI(
    title="다차원 감정 검색 API Gateway",
    description="Python FastAPI ↔ Rust gRPC 엔진",
    lifespan=lifespan
)

frontend_urls_str = os.getenv("FRONTEND_URL", "http://localhost:5173")
origins = [url.strip() for url in frontend_urls_str.split(",")]

app.add_middleware(
    CORSMiddleware,
    allow_origins=origins,
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

app.include_router(emotion_router)