import grpc
from fastapi import APIRouter, HTTPException

from app.schemas.emotion import VectorSearchReq, TaxonomySearchReq, TextSearchReq
from app.grpc_client import emotion_search_pb2
from app.core.server import grpc_context
from app.core.config import logger

router = APIRouter(prefix="/api/v1/search", tags=["Emotion Search"])

@router.post("/vector", summary="2차원 백테(VA) 기반 유사도 검색")
async def search_by_vector(req: VectorSearchReq):
    try:
        grpc_req = emotion_search_pb2.VectorSearchRequest(
            target_vector=req.target_vector, limit=req.limit
        )
        res = await grpc_context["stub"].SearchByVector(grpc_req)

        logger.info(f"/vector 검색 결과: {[e.word for e in res.emotions]}")
        return {
            "emotions": [
                {
                    "id": e.id,
                    "word": e.word,
                    "definition": e.definition,
                    "taxonomy_path": e.taxonomy_path,
                    "va_vector": list(e.va_vector)
                } for e in res.emotions
            ]
        }
    except grpc.aio.AioRpcError as e:
        logger.error(f"gRPC Vector 통신 장애: {e.details()}")
        raise HTTPException(status_code=500, detail="엔진 서버 오류")

@router.post("/taxonomy", summary="계층 분류(ltree) 검색")
async def search_by_taxonomy(req: TaxonomySearchReq):
    try:
        grpc_req = emotion_search_pb2.TaxonomySearchRequest(
            path_query=req.path_query, limit=req.limit
        )
        res = await grpc_context["stub"].SearchByTaxonomy(grpc_req)

        logger.info(f"/taxonomy 검색 결과: {[e.word for e in res.emotions]}")
        return {
            "emotions": [
                {
                    "id": e.id,
                    "word": e.word,
                    "definition": e.definition,
                    "taxonomy_path": e.taxonomy_path,
                    "va_vector": list(e.va_vector)
                } for e in res.emotions
            ]
        }
    except grpc.aio.AioRpcError as e:
        logger.error(f"gRPC Taxonomy 통신 장애: {e.details()}")
        raise HTTPException(status_code=500, detail="엔진 서버 오류")

@router.post("/text", summary="사전적 의미 풀텍스트 검색")
async def search_by_text(req: TextSearchReq):
    try:
        grpc_req = emotion_search_pb2.TextSearchRequest(
            query=req.query, limit=req.limit
        )
        res = await grpc_context["stub"].SearchByText(grpc_req)

        logger.info(f"/text 검색 결과: {[e.word for e in res.emotions]}")
        return {
            "emotions": [
                {
                    "id": e.id,
                    "word": e.word,
                    "definition": e.definition,
                    "taxonomy_path": e.taxonomy_path,
                    "va_vector": list(e.va_vector)
                } for e in res.emotions
            ]
        }
    except grpc.aio.AioRpcError as e:
        logger.error(f"gRPC Text 통신 장애: {e.details()}")
        raise HTTPException(status_code=500, detail="엔진 서버 오류")