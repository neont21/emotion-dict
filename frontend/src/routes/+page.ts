import { searchByVector } from '$lib/api';
import type { Emotion } from '$lib/generated/emotion_search';

export const ssr = false;

export async function load() {
    let initialEmotions: Emotion[] = [];
    try {
        initialEmotions = await searchByVector(0, 0, 1000);
    } catch (e) {
        console.error("초기 데이터 로딩 실패:", e);
    }

    return {
        initialEmotions
    }
}