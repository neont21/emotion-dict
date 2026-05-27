-- pgvector: 다차원 벡터(VAD) 검색용 유클리디안/코사인 거리 계산 확장
CREATE EXTENSION IF NOT EXISTS vector;

-- ltree: 트리 형태의 계층적 데이터(Taxonomy)를 효율적으로 저장하고 검색하는 확장
CREATE EXTENSION IF NOT EXISTS ltree;

-- pg_trgm: Full-Text Search를 보조하기 위한 트라이그램 유사도 검색 확장 (오타 교정 등에 유용)
CREATE EXTENSION IF NOT EXISTS pg_trgm;