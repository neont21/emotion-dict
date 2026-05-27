pub mod pb;
pub mod service;

use sqlx::postgres::PgPoolOptions;
use std::env;
use std::net::SocketAddr;
use tracing_subscriber::FmtSubscriber;
use tonic::transport::Server;

use crate::pb::emotion::emotion_search_service_server::EmotionSearchServiceServer;
use crate::service::MyEmotionSearchService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if dotenvy::from_path("../.env").is_err() {
        tracing::info!("로컬 .env 파일을 찾을 수 없습니다. 시스템 환경 변수를 사용합니다.");
    }

    let subscriber = FmtSubscriber::builder()
        .with_max_level(tracing::Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("로깅 인프라 초기화에 실패했습니다.");
    
    tracing::info!("로그 엔진 서버 실행...");
    
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL이 설정되어 있지 않습니다.");
    tracing::info!("DB 연결 중...");
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(&db_url)
        .await
        .expect("DB 연결 실패");
    tracing::info!("DB 연결 완료");

    // gRPC 서버 설정 빛 실행
    let addr: SocketAddr = env::var("GRPC_HOST")
        .unwrap_or_else(|_| "192.127.0.1:50051".to_string())
        .parse()?;

    tracing::info!("gRPC 서버 수신 대기 중: {}", addr);

    // 서비스 인스턴스 생성 및 Tonic 서버 래핑
    let emotion_service = MyEmotionSearchService::new(pool.clone());
    let svc = EmotionSearchServiceServer::new(emotion_service);

    Server::builder()
        .add_service(svc)
        .serve_with_shutdown(addr, shutdown_signal())
        .await?;

    tracing::info!("gRPC 서버가 안전하게 종료되었습니다.");

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Ctrl+C 시그널 핸들러 설치 실패");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM 신호 핸들러 생성에 실패했습니다.")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    // tokio::select! 를 사용하여 두 신호 중 하나라도 발생하면 즉시 반환
    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Ctrl+C (SIGINT) 수신: 서버의 우아한 종료를 시작합니다...");
        },
        _ = terminate => {
            tracing::info!("SIGTERM 수신: 서버의 우아한 종료를 시작합니다...");
        },
    }
}