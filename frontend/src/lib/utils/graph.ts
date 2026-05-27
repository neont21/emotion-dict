import { slide } from 'svelte/transition';
import type { Emotion } from '../generated/emotion_search';
import type { Node, Edge } from 'vis-network';

export interface GraphData {
    nodes: Node[];
    edges: Edge[];
}

// 두 감정의 VA 벡터 간 유클리드 거리 계산
function getDistance(v1: number[], v2: number[]) {
    if (v1.length < 2 || v2.length < 2)
        return 0;

    return Math.sqrt(Math.pow(v1[0] - v2[0], 2) + Math.pow(v1[1] - v2[1], 2));
}

function getRgba(hex: string, alpha: number) {
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function getGradientRgba(vValue: number, alpha: number) {
    const v = Math.max(-1.0, Math.min(1.0, vValue)); // -1.0 ~ 1.0 제한

    // 중립(0.0) = 회색 (148, 163, 184)
    // 긍정(1.0) = 파랑 (74, 144, 226)
    // 부정(-1.0) = 빨강 (226, 74, 74)
    let r, g, b;
    if (v >= 0) {
        r = Math.round(148 + v * (74 - 148));
        g = Math.round(163 + v * (144 - 163));
        b = Math.round(184 + v * (226 - 184));
    } else {
        const factor = Math.abs(v);
        r = Math.round(148 + factor * (226 - 148));
        g = Math.round(163 + factor * (74 - 163));
        b = Math.round(184 + factor * (74 - 184));
    }
    return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

/**
 * 감정 노드를 생성하고 VA 유사도에 따라 관걔선 생성
 * @param emotions 434개의 전체 감정 리스트
 * @param focusedWords 현재 선택되었거나 검색된 단어들의 배열
 */
export function buildEmotionNetwork(emotions: Emotion[], focusedWords: string[] = []): GraphData {
    const nodes: Node[] = [];
    const edges: Edge[] = [];

    const adjList = new Map<string, Set<string>>();
    emotions.forEach(e => adjList.set(e.word, new Set()));

    const baseEdges: { id: string, from: string, to: string }[] = [];
    const edgeSet = new Set<string>();

    // 각 노드에 기본 간선과 인접 리스트 생성
    emotions.forEach((emotion) => {
        if (emotion.vaVector && emotion.vaVector.length >= 2) {
            const neighbors = emotions
                .filter(e => e.word !== emotion.word && e.vaVector && e.vaVector.length >= 2)
                .map(e => ({
                    word: e.word,
                    dist: getDistance(emotion.vaVector!, e.vaVector!)
                }))
                .sort((a, b) => a.dist - b.dist)
                .slice(0, 2);
            
            neighbors.forEach(n => {
                const edgeId = [emotion.word, n.word].sort().join('-');
                if (!edgeSet.has(edgeId)) {
                    edgeSet.add(edgeId);
                    baseEdges.push({
                        id: edgeId,
                        from: emotion.word,
                        to: n.word
                    });
                    adjList.get(emotion.word)?.add(n.word);
                    adjList.get(n.word)?.add(emotion.word);
                }
            });
        }
    });

    // 포커스된 단어의 직접적인 이웃 탐색
    const neighborWords = new Set<string>();
    const isIdle = focusedWords.length === 0;

    if (!isIdle) {
        focusedWords.forEach(fw => {
            const neighbors = adjList.get(fw);
            if (neighbors) {
                neighbors.forEach(n => {
                    if (!focusedWords.includes(n)) {
                        neighborWords.add(n);
                    }
                });
            }
        });
    }

    // 계산된 관계성을 바탕으로 노드 시각화
    emotions.forEach((emotion) => {
        const isFocused = focusedWords.includes(emotion.word);
        const isNeighbor = neighborWords.has(emotion.word);

        // 기본값
        let alpha = 0.3;
        let size = 10;
        let fontSize = 10;
        let fontColor = 'rgba(51, 51, 51, 0.3)';

        if (isIdle) {
            // 전체 조명
            alpha = 0.6;
            size = 12;
            fontSize = 12;
            fontColor = 'rgba(51, 51, 51, 0.6)';
        } else if (isFocused) {
            // 최대 강조
            alpha = 1.0;
            size = 24;
            fontSize = 20;
            fontColor = '#333333';
        } else if (isNeighbor) {
            // 중간 강조
            alpha = 0.8;
            size = 16;
            fontSize = 16;
            fontColor = 'rgba(51, 51, 51, 0.8)';
        }

        const vValue = emotion.vaVector && emotion.vaVector.length > 0 ?
            emotion.vaVector[0] : 0;
        const nodeBgColor = getGradientRgba(vValue, alpha);
        const nodeBorderColor = getRgba('#FFFFFF', isFocused ? 1.0 : alpha);

        nodes.push({
            id: emotion.word,
            label: emotion.word,
            shape: 'dot',
            size: size,
            color: {
                background: getGradientRgba(vValue, alpha),
                border: getRgba('#ffffff', alpha),
                highlight: {
                    background: nodeBgColor,
                    border: getRgba('#ffffff', 1.0),
                },
                hover: {
                    background: nodeBgColor,
                    border: nodeBorderColor,
                }
            },
            font: {
                color: fontColor,
                size: fontSize,
                strokeWidth: isFocused ? 2 : (isNeighbor || isIdle ? 1 : 0),
                strokeColor: '#ffffff',
            },
            title: emotion.word
        });
    });

    // 계산된 관계성을 바탕으로 간선 시각화
    baseEdges.forEach(edge => {
        const fromFocused = focusedWords.includes(edge.from);
        const toFocused = focusedWords.includes(edge.to);
        const fromNeighbor = neighborWords.has(edge.from);
        const toNeighbor = neighborWords.has(edge.to);

        // 기본값
        let edgeAlpha = 0.1;
        let edgeWidth = 1;

        if (isIdle) {
            // 전체 조명
            edgeAlpha = 0.3;
        } else if ((fromFocused && toNeighbor) || (toFocused && fromNeighbor) || (fromFocused && toFocused)) {
            // 최대 강조
            edgeAlpha = 0.8;
            edgeWidth = 2;
        } else if (fromNeighbor && toNeighbor) {
            // 중간 강조
            edgeAlpha = 0.6;
        }

        edges.push({
            id: edge.id,
            from: edge.from,
            to: edge.to,
            color: {
                color: '#94A3B8',
                opacity: edgeAlpha,
            },
            width: edgeWidth,
            smooth: {
                enabled: true,
                type: 'continuous',
                roundness: 0.5,
            }
        });
    });

    return { nodes, edges };
}