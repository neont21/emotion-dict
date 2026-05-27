use pgvector::Vector;
use sqlx::PgPool;
use tonic::{Request, Response, Status};

use crate::pb::emotion::emotion_search_service_server::EmotionSearchService;
use crate::pb::emotion::{
    Emotion,
    SearchResponse,
    TaxonomySearchRequest,
    TextSearchRequest,
    VectorSearchRequest
};

/// gRPC 서비스를 구현할 구조체
pub struct MyEmotionSearchService {
    pool: PgPool,
}

impl MyEmotionSearchService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[tonic::async_trait]
impl EmotionSearchService for MyEmotionSearchService {
    /// 다차원 벡터 (VA) 기반 유사도 검색 (K-NN)
    async fn search_by_vector(
        &self,
        request: Request<VectorSearchRequest>,
    ) -> Result<Response<SearchResponse>, Status> {
        let req = request.into_inner();
        let target = req.target_vector;

        if target.len() != 2 {
            return Err(Status::invalid_argument("VA 벡터는 반드시 2차원이어야 합니다."));
        }

        // pgvector의 Vector 타입으로 변환
        let query_vector = Vector::from(target.clone());
        // DB 부하 방지를 위한 건수 제한
        let limit = req.limit.clamp(1, 500) as i64;

        tracing::info!("벡터 검색 요청: VA = {:?}, Limit = {}", target, limit);

        let records = sqlx::query!(
            r#"
            SELECT id, word, definition, taxonomy_path::text as taxonomy_path, va_vector::text as va_vector
            FROM emotions
            ORDER BY va_vector <=> $1
            LIMIT $2
            "#,
            query_vector as Vector,
            limit,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("벡터 검색 쿼리 실패: {:?}", e);
            Status::internal("DB 검색 중 오류가 발생했습니다.")
        })?;

        // DB 쿼리 결과를 Protobuf 모델로 변환
        let emotions = records.into_iter().map(|rec| Emotion {
            id: rec.id.to_string(),
            word: rec.word,
            definition: rec.definition,
            taxonomy_path: rec.taxonomy_path.unwrap_or_default(),
            va_vector: parse_vector_string(&rec.va_vector.unwrap_or_default()),
        }).collect();

        Ok(Response::new(SearchResponse {
            emotions
        }))
    }

    /// 계층(Taxonomy) 구조 기반 검색
    async fn search_by_taxonomy(
        &self,
        request: Request<TaxonomySearchRequest>,
    ) -> Result<Response<SearchResponse>, Status> {
        let req = request.into_inner();

        // DB 부하 방지를 위한 건수 제한
        let limit = req.limit.clamp(1, 500) as i64;

        tracing::info!("Taxonomy 검색 요청: Path = {:?}, Limit = {}", req.path_query, limit);

        let records = sqlx::query!(
            r#"
            SELECT id, word, definition, taxonomy_path::text as taxonomy_path, va_vector::text as va_vector
            FROM emotions
            WHERE taxonomy_path ~ CAST($1::text AS lquery)
            LIMIT $2
            "#,
            req.path_query,
            limit,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("Taxonomy 검색 실패: {:?}", e);
            Status::internal("분류 검색 중 오류가 발생했습니다.")
        })?;
        
        // DB 쿼리 결과를 Protobuf 모델로 변환
        let emotions = records.into_iter().map(|rec| Emotion {
            id: rec.id.to_string(),
            word: rec.word,
            definition: rec.definition,
            taxonomy_path: rec.taxonomy_path.unwrap_or_default(),
            va_vector: parse_vector_string(&rec.va_vector.unwrap_or_default()),
        }).collect();

        Ok(Response::new(SearchResponse {
            emotions
        }))
    }

    /// Full-Text Search (텍스트 기반 검색)
    async fn search_by_text(
        &self,
        request: Request<TextSearchRequest>,
    ) -> Result<Response<SearchResponse>, Status> {
        let req = request.into_inner();

        // DB 부하 방지를 위한 건수 제한
        let limit = req.limit.clamp(1, 500) as i64;

        tracing::info!("텍스트 검색 요청: Query = {:?}, Limit = {}", req.query, limit);

        let records = sqlx::query!(
            r#"
            SELECT id, word, definition, taxonomy_path::text as taxonomy_path, va_vector::text as va_vector
            FROM emotions
            WHERE search_vector @@ plainto_tsquery('simple', $1)
            LIMIT $2
            "#,
            req.query,
            limit,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("텍스트 검색 실패: {:?}", e);
            Status::internal("분류 검색 중 오류가 발생했습니다.")
        })?;
        
        // DB 쿼리 결과를 Protobuf 모델로 변환
        let emotions = records.into_iter().map(|rec| Emotion {
            id: rec.id.to_string(),
            word: rec.word,
            definition: rec.definition,
            taxonomy_path: rec.taxonomy_path.unwrap_or_default(),
            va_vector: parse_vector_string(&rec.va_vector.unwrap_or_default()),
        }).collect();

        Ok(Response::new(SearchResponse {
            emotions
        }))
    
    }
}

/// DB에서 반환된 문자열 형태의 배열을 파싱하는 유틸리티 함수
fn parse_vector_string(vec_str: &str) -> Vec<f32> {
    let clean_str = vec_str.trim_matches(|c| c == '[' || c == ']');
    clean_str.split(',')
        .filter_map(|s| s.trim().parse::<f32>().ok())
        .collect()
}