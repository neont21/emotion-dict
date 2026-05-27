# /// script
# requires-python = ">=3.12"
# dependencies = [
#     "asyncpg",
#     "python-dotenv",
# ]
# ///

import asyncio
import csv
import logging
import signal
import sys
import os
from pathlib import Path
from typing import List, Tuple

import asyncpg
from dotenv import load_dotenv

# 로깅 및 환경 변수 설정
logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(message)s",
    datefmt="%Y-%m-%d %H:%M:%S",
)
logger = logging.getLogger(__name__)

# 스크립트(scripts/data_pipeline/seed_emotions.py) 위치 기준 루트 디렉토리
BASE_DIR = Path(__file__).resolve().parent.parent.parent
load_dotenv(dotenv_path=BASE_DIR / ".env")

CSV_FILE_PATH = BASE_DIR / "data" / "emotions.csv"

# 우아한 종료 (Graceful Shutdown)
shutdown_event = asyncio.Event()

def handle_sigint(sig, frame):
    logger.warning("Ctrl+C 감지: 데이터 적재를 중단하고 리소스를 정리합니다...")
    shutdown_event.set()

signal.signal(signal.SIGINT, handle_sigint)

# 비즈니스 로직
def normalize_vad(score: float) -> float:
    return round((score - 5.0) / 4.0, 4)

def determine_taxonomy(valence: float, arousal: float) -> str:
    val_path = "positive" if valence > 0 else "negative" if valence < 0 else "neutral"
    aro_path = "high_arousal" if arousal > 0 else "low_arousal" if arousal < 0 else "neutral_arousal"
    return f"{val_path}.{aro_path}"

async def seed_from_local_csv():
    db_url = os.getenv("DATABASE_URL")
    if not db_url:
        logger.error("DATABASE_URL 환경 변수가 설정되지 않았습니다.")
        sys.exit(1)

    if not CSV_FILE_PATH.exists():
        logger.error(f"데이터 파일을 찾을 수 없습니다: {CSV_FILE_PATH}")
        sys.exit(1)

    records_to_insert: List[Tuple] = []
    logger.info(f"로컬 파일({CSV_FILE_PATH.name})에서 데이터를 파싱합니다...")
    
    try:
        with open(CSV_FILE_PATH, mode="r", encoding="utf-8") as f:
            reader = csv.DictReader(f)
            for row_idx, row in enumerate(reader, start=1):
                try:
                    word = row.get("단어", "").strip()
                    definition = row.get("의미", "사전적 정의 없음").strip()
                    v_raw = float(row.get("쾌-불쾌", 5.0))
                    a_raw = float(row.get("활성화", 5.0))

                    if not word: continue

                    v_norm = normalize_vad(v_raw)
                    a_norm = normalize_vad(a_raw)
                    
                    taxonomy = determine_taxonomy(v_norm, a_norm)
                    va_vector = f"[{v_norm}, {a_norm}]"

                    records_to_insert.append((word, definition, taxonomy, va_vector))
                except ValueError as e:
                    logger.warning(f"{row_idx}번째 행 파싱 오류: {e}")
    except Exception as e:
        logger.error(f"파일 읽기 실패: {e}")
        return

    logger.info(f"총 {len(records_to_insert)}개의 데이터를 파싱 완료했습니다.")
    if shutdown_event.is_set(): return

    logger.info("데이터베이스에 연결하여 벌크 삽입을 시작합니다...")
    conn = None
    try:
        conn = await asyncpg.connect(db_url)
        query = """
            INSERT INTO emotions (word, definition, taxonomy_path, va_vector)
            VALUES ($1, $2, $3::ltree, $4::vector)
            ON CONFLICT (word) DO NOTHING;
        """
        await conn.executemany(query, records_to_insert)
        logger.info("데이터 삽입이 완벽하게 처리되었습니다!")
    except asyncpg.PostgresError as e:
        logger.error(f"데이터베이스 에러 발생: {e}")
    finally:
        if conn:
            await conn.close()
            logger.info("데이터베이스 연결을 안전하게 종료했습니다.")

if __name__ == "__main__":
    try:
        asyncio.run(seed_from_local_csv())
    except KeyboardInterrupt:
        pass