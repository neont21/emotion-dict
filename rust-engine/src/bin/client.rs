// 서버(main.rs)와 모듈을 분리하기 위해, pb 모듈을 경로 지정으로 직접 포함합니다.
#[path = "../pb.rs"]
pub mod pb;

use pb::emotion::emotion_search_service_client::EmotionSearchServiceClient;
use pb::emotion::{TaxonomySearchRequest, TextSearchRequest, VectorSearchRequest};
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 gRPC 서버에 연결 중...");
    let mut client = EmotionSearchServiceClient::connect("http://127.0.0.1:50051").await?;
    println!("✅ 연결 성공!\n");

    // ==========================================================
    // 1. 2차원 벡터(VA) 검색 테스트 (K-NN)
    // ==========================================================
    // 긍정적(0.8)이고 고각성(0.8)인 감정(예: 환희, 벅참)을 질의합니다.
    let start = Instant::now();
    let req = tonic::Request::new(VectorSearchRequest {
        target_vector: vec![0.8, 0.8],
        limit: 3,
    });
    let res = client.search_by_vector(req).await?.into_inner();
    let elapsed = start.elapsed();

    println!("=== 1. 다차원 벡터(VA) K-NN 검색 ===");
    println!("⏱️ 소요 시간: {:?}", elapsed);
    for e in res.emotions {
        println!(" - {} (V: {}, A: {}) / 경로: {}", e.word, e.va_vector[0], e.va_vector[1], e.taxonomy_path);
    }
    println!();

    // ==========================================================
    // 2. 계층 분류(Taxonomy) 검색 테스트
    // ==========================================================
    // 부정적(negative)인 상위 카테고리에 속한 모든 하위 감정을 질의합니다.
    let start = Instant::now();
    let req = tonic::Request::new(TaxonomySearchRequest {
        path_query: "negative.*".to_string(), // lquery 문법
        limit: 5,
    });
    let res = client.search_by_taxonomy(req).await?.into_inner();
    let elapsed = start.elapsed();

    println!("=== 2. 계층 분류(ltree) 트리 검색 ===");
    println!("⏱️ 소요 시간: {:?}", elapsed);
    for e in res.emotions {
        println!(" - {} [{}]", e.word, e.taxonomy_path);
    }
    println!();

    // ==========================================================
    // 3. 텍스트(FTS) 검색 테스트
    // ==========================================================
    let start = Instant::now();
    let req = tonic::Request::new(TextSearchRequest {
        query: "마음이 어둡고".to_string(),
        limit: 2,
    });
    let res = client.search_by_text(req).await?.into_inner();
    let elapsed = start.elapsed();

    println!("=== 3. 텍스트(FTS) 역인덱스 검색 ===");
    println!("⏱️ 소요 시간: {:?}", elapsed);
    for e in res.emotions {
        println!(" - {}: {}", e.word, e.definition);
    }

    Ok(())
}