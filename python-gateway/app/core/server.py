import grpc
from contextlib import asynccontextmanager
from fastapi import FastAPI

from app.core.config import logger, GRPC_SERVER_ADDR
from app.grpc_client import emotion_search_pb2_grpc

# gRPC 연결 상태 관리를 위한 전역 딕셔너리
grpc_context = {"channel": None, "stub": None}

@asynccontextmanager
async def lifespan(app: FastAPI):
    """서버 시작 시 gRPC 채널을 열고, 종료 시 안전하게 닫습니다."""
    logger.info(f"🚀 게이트웨이 시작: Rust 엔진({GRPC_SERVER_ADDR}) 연결 중...")
    
    channel = grpc.aio.insecure_channel(GRPC_SERVER_ADDR)
    grpc_context["channel"] = channel
    grpc_context["stub"] = emotion_search_pb2_grpc.EmotionSearchServiceStub(channel)
    
    yield
    
    logger.info("🛑 종료 신호 감지: gRPC 채널을 안전하게 닫습니다...")
    await channel.close()
    logger.info("✅ 리소스 정리 완료.")