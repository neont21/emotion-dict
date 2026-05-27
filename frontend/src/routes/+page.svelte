<script lang='ts'>
    import SearchBar from '$lib/components/SearchBar.svelte';
    import Network from '$lib/components/Network.svelte';
    import DetailPanel from '$lib/components/DetailPanel.svelte';
    import { searchByText, searchByTaxonomy, searchByVector } from '$lib/api';
    import { buildEmotionNetwork } from '$lib/utils/graph';
    import type { Emotion } from '$lib/generated/emotion_search';

    // +page.ts 초기 데이터 사용
    let { data } = $props();

    const allEmotions = $derived(data.initialEmotions);

    let focusedWords = $state<string[]>([]);

    let selectedEmotion = $derived(
        focusedWords.length === 1
            ? allEmotions.find(e => e.word === focusedWords[0]) || null
            : null
    );

    let graphData = $derived(buildEmotionNetwork(allEmotions, focusedWords));

    // Search Bar에서 트리거
    async function handleSearch(query: string, type: 'text' | 'taxonomy') {
        try {
            let results: Emotion[] = [];
            if (type === 'text') {
                results = await searchByText(query, 1000);
            } else {
                results = await searchByTaxonomy(query, 1000);
                console.log("🐛 계층 검색 응답 데이터:", results);
            }

            if (results && results.length > 0) {
                focusedWords = results.map(e => e.word);
            } else {
                alert('검색 결과가 없습니다.');
                focusedWords = [];
            }
        } catch (error) {
            console.error(error);
            alert("데이터를 불러오는 중 문제가 발생했습니다.");
        }
    }

    // Network 노드 클릭 시 트리거
    function handleNodeClick(nodeId: string) {
        focusedWords = nodeId ? [nodeId] : [];
    }
</script>

<div class="dashboard">
    <header class="header">
        <div class="title-area">
            <h1>감정 네트워크 탐색기</h1>
            <p>단어의 의미와 심리학적 분류를 시각적으로 탐색하세요.</p>
        </div>
        <div class="search-area">
            <SearchBar onSearch={handleSearch} {allEmotions}/>
        </div>
    </header>

    <main class="content-grid">
        <section class="network-section">
            {#if allEmotions.length === 0}
                <p>데이터를 불러오지 못했거나 결과가 없습니다.</p>
            {:else}
                <Network
                    {graphData}
                    {focusedWords}
                    onNodeClick={handleNodeClick}
                />
            {/if}
        </section>

        <section class="panel-section">
            <DetailPanel {selectedEmotion} />
        </section>
    </main>
</div>
<style>
    .dashboard {
        max-width: 1400px;
        margin: 0 auto;
        padding: 2rem;
        height: 100vh;
        display: flex;
        flex-direction: column;
        box-sizing: border-box;
    }

    .header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-bottom: 2rem;
        gap: 2rem;
    }

    .title-area h1 {
        margin: 0 0 0.5rem 0;
        font-size: 1.8rem;
        color: var(--text-primary);
    }

    .title-area p {
        margin: 0;
        color: var(--text-secondary);
    }

    .search-area {
        flex: 1;
        max-width: 600px;
    }

    .content-grid {
        display: flex;
        gap: 1.5rem;
        flex: 1;
        min-height: 0;
    }

    .network-section {
        flex: 1;
        min-height: 0;
        min-width: 0;
    }

    .panel-section {
        width: 320px;
        flex-shrink: 0;
    }

    /* 태블릿 이하: 패널을 네트워크 아래로 */
    @media (max-width: 1024px) {
        .content-grid {
            flex-direction: column;
            overflow-y: auto;
        }

        .network-section {
            flex: 0 0 auto;
            width: 100%;
            height: min(52vh, 520px);
            min-height: 280px;
        }

        .network-section :global(.network-container) {
            height: 100%;
            min-height: 280px;
        }

        .panel-section {
            width: 100%;
            max-width: none;
            flex-shrink: 0;
        }

        .panel-section :global(.detail-panel) {
            width: 100%;
            max-width: 100%;
            box-sizing: border-box;
        }
    }

    /* 모바일: 검색창을 제목 아래로 */
    @media (max-width: 768px) {
        .dashboard {
            padding: 1rem;
        }

        .header {
            flex-direction: column;
            align-items: stretch;
            gap: 1.25rem;
            margin-bottom: 1.25rem;
        }

        .title-area h1 {
            font-size: 1.5rem;
        }

        .search-area {
            flex: none;
            max-width: none;
            width: 100%;
        }

        .network-section {
            height: min(68vh, 600px);
            min-height: 360px;
        }

        .network-section :global(.network-container) {
            min-height: 360px;
        }
    }
</style>