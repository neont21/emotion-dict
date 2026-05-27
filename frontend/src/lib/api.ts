import type { Emotion } from './generated/emotion_search';
import { PUBLIC_API_BASE_URL } from '$env/static/public';
  
export interface SearchResponse {
    emotions: Emotion[];
}

/**
 * 백엔드의 SnakeCase JSON 응답을 프론트엔드의 CamelCase 타입으로 변환
 */
function mapEmotion(data: any): Emotion {
    return {
        ...data,
        taxonomyPath: data.taxonomy_path,
        vaVector: data.va_vector
    } as Emotion;
}


/**
 * 2차원 벡터(VA) 기반 K-NN 검색을 수행
 * @param v 정서가 (Valence, -1.0 ~ 1.0)
 * @param a 각성가 (Arousal, -1.0 ~ 1.0)
 * @param limit 반환할 결과 수
 */
export async function searchByVector(v: number, a: number, limit: number = 500): Promise<Emotion[]> {
    const response = await fetch(`${PUBLIC_API_BASE_URL}/vector`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ target_vector: [v, a], limit })
    });

    if (!response.ok) 
        throw new Error('벡터 검색 중 오류가 발생했습니다.');

    const data: SearchResponse = await response.json();
    return data.emotions.map(mapEmotion);
}

/**
 * 계층 분류(ltree) 기반 검색을 수행합니다.
 * @param pathQuery ltree 쿼리 문자열 (예: "negative.low_arousal.*")
 */
export async function searchByTaxonomy(pathQuery: string, limit: number = 500): Promise<Emotion[]> {
    const response = await fetch(`${PUBLIC_API_BASE_URL}/taxonomy`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ path_query: pathQuery, limit })
    });

    if (!response.ok)
        throw new Error('분류 검색 중 오류가 발생했습니다.');

    const data: SearchResponse = await response.json();
    return data.emotions.map(mapEmotion);
}

/**
 * 텍스트(FTS) 역인덱스 기반 검색을 수행합니다.
 * @param query 검색어 쿼리 문자열
 */
export async function searchByText(query: string, limit: number = 500): Promise<Emotion[]> {
    const response = await fetch(`${PUBLIC_API_BASE_URL}/text`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ query, limit })
    });

    if (!response.ok)
        throw new Error('텍스트 검색 중 오류가 발생했습니다.');

    const data: SearchResponse = await response.json();
    return data.emotions.map(mapEmotion);
}