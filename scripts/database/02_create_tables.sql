-- 감정 사전 테이블 생성
CREATE TABLE emotions (
    -- 최적화: B-Tree 인덱스 파편화를 방지하고 순차적 I/O를 유도하는 네이티브 uuid_v7() 사용
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    word VARCHAR(100) NOT NULL UNIQUE,
    definition TEXT NOT NULL,
    taxonomy_path ltree NOT NULL,
    va_vector vector(2) NOT NULL,
    search_vector tsvector GENERATED ALWAYS AS (
        to_tsvector('simple', word || ' ' || definition)
    ) STORED
);

-- ==========================================
-- 데이터베이스 메타데이터 문서화
-- ==========================================
COMMENT ON TABLE emotions IS '다차원 감정 단어 사전 테이블';
COMMENT ON COLUMN emotions.id IS '고유 식별자 (UUID v7: 시간순 정렬로 B-Tree 최적화 적용)';
COMMENT ON COLUMN emotions.word IS '감정 단어 (예: 기쁨, 슬픔)';
COMMENT ON COLUMN emotions.definition IS '사전적 정의 및 부가 설명';
COMMENT ON COLUMN emotions.taxonomy_path IS '계층적 분류 경로 (ltree 구조, 예: positive.high_arousal.joy)';
COMMENT ON COLUMN emotions.va_vector IS '정서가, 각성가 2차원 벡터 (HNSW 인덱스 적용)';
COMMENT ON COLUMN emotions.search_vector IS '단어 및 정의 기반 Full-Text Search를 위한 벡터 (자동 생성 및 저장)';

-- ==========================================
-- 인덱스 생성
-- ==========================================
-- 1. 벡터 검색 인덱스 (HNSW)
-- IVFFlat보다 구축은 느리지만 검색 속도(Recall)와 성능이 압도적으로 우수한 최신 알고리즘입니다.
-- vector_cosine_ops: 코사인 유사도 기반 검색을 최적화합니다.
CREATE INDEX idx_emotions_va_vector ON emotions USING hnsw (va_vector vector_cosine_ops);
-- 2. 계층(Taxonomy) 검색 인덱스 (GiST)
-- ltree 데이터 타입에 대한 계층 질의(예: 특정 노드의 하위 노드 모두 찾기)를 고속화합니다.
CREATE INDEX idx_emotions_taxonomy ON emotions USING gist (taxonomy_path);
-- 3. Full-Text Search 인덱스 (GIN)
-- TSVector 텍스트 매칭을 비약적으로 빠르게 만듭니다.
CREATE INDEX idx_emotions_search_vector ON emotions USING gin (search_vector);