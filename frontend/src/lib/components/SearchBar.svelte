<script lang="ts">
    import type { Emotion } from '$lib/generated/emotion_search';
    
    let { onSearch, allEmotions = [] } = $props<{
        onSearch: (query: string, type: 'text' | 'taxonomy') => void;
        allEmotions: Emotion[];
    }>();

    let searchType = $state<'text' | 'taxonomy'>('text');

    // 텍스트 검색 시 사용
    let textQuery = $state('');

    // 계층 검색 시 사용
    let taxonomyLevel1 = $state('*');
    let taxonomyLevel2 = $state('*');

    let showSuggestions = $state(false);
    let suggestions = $derived(
        textQuery.trim().length > 0
        ? allEmotions.filter((e: Emotion) => e.word.includes(textQuery.trim())).slice(0, 5)
        : []
    );

    let focusedIndex = $state(-1);
    $effect(() => {
        if (textQuery) {
            focusedIndex = -1;
        }
    });

    function handleSubmit(e?: Event) {
        if (e) e.preventDefault();
        showSuggestions = false;

        if (searchType == 'text') {
            if (textQuery.trim()) {
                onSearch(textQuery, 'text');
            }
        } else {
            const pathQuery = `${taxonomyLevel1}.${taxonomyLevel2}.*`;
            console.log("계층 검색:", pathQuery);
            onSearch(pathQuery, 'taxonomy');
        }
    }

    function selectSuggestion(word: string) {
        textQuery = word;
        showSuggestions = false;
        handleSubmit();
    }

    // 추천 검색어 키보드 제어
    function handleKeydown(e: KeyboardEvent) {
        if (searchType !== 'text' || !showSuggestions || suggestions.length === 0) return;

        if (e.key === 'ArrowDown') {
            e.preventDefault();
            focusedIndex = focusedIndex + 1 >= suggestions.length ? 0 : focusedIndex + 1;
        } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            focusedIndex = focusedIndex - 1 < 0 ? suggestions.length - 1 : focusedIndex - 1;
        } else if (e.key === 'Enter') {
            if (e.isComposing) return; 
            
            e.preventDefault(); // 기본 폼 제출 방지
            
            if (focusedIndex >= 0) {
                selectSuggestion(suggestions[focusedIndex].word);
            } else {
                selectSuggestion(suggestions[0].word);
            }
        } else if (e.key === 'Escape') {
            showSuggestions = false;
        }
    }
</script>

<form class="search-bar" onsubmit={handleSubmit}>
    <select bind:value={searchType} class="type-select">
        <option value="text">의미 검색</option>
        <option value="taxonomy">계층 검색</option>
    </select>

    <div class="input-area">
        {#if searchType === 'text'}
            <div class="autocomplete-wrapper">
                <input
                    type="text"
                    bind:value={textQuery}
                    onfocus={() => showSuggestions = true}
                    oninput={() => showSuggestions = true}
                    onblur={() => setTimeout(() => showSuggestions = false, 150)}
                    onkeydown={handleKeydown}
                    placeholder="예: 마음이, 슬픔..."
                    class="search-input"
                />
                {#if showSuggestions && suggestions.length > 0}
                    <ul class="suggestions-list">
                        {#each suggestions as emotion, i}
                            <li class={i === focusedIndex ? 'focused' : ''}>
                                <button
                                    type="button"
                                    class="suggestion-btn"
                                    onclick={() => selectSuggestion(emotion.word)}
                                >
                                    {@html emotion.word.replace(textQuery.trim(), `<strong>${textQuery.trim()}</strong>`)}
                                </button>
                            </li>
                        {/each}
                    </ul>
                {/if}
            </div>
        {:else}
            <div class="taxonomy-selectors">
                <select bind:value={taxonomyLevel1} class="tax-select">
                    <option value="*">전체</option>
                    <option value="positive">긍정적</option>
                    <option value="neutral">중립적</option>
                    <option value="negative">부정적</option>
                </select>

                <span class="divider">▶</span>

                <select bind:value={taxonomyLevel2} class="tax-select">
                    <option value="*">전체</option>
                    <option value="high_arousal">높은 에너지</option>
                    <option value="low_arousal">낮은 에너지</option>
                </select>
            </div>
        {/if}
    </div>

    <button type="submit" class="search-btn">검색</button>
</form>

<style>
    .search-bar {
        display: flex;
        gap: 0.75rem;
        background-color: var(--bg-panel);
        padding: 1rem;
        border-radius: 8px;
        box-shadow: var(--shadow-sm);
        margin-bottom: 1rem;
        align-items: center;
    }

    .input-area {
        flex: 1;
        display: flex;
    }

    .type-select, .search-input, .tax-select, .search-btn {
        padding: 0.75rem;
        border: 1px solid var(--border-light);
        border-radius: 6px;
        font-size: 1rem;
    }

    .type-select {
        background-color: var(--bg-muted);
        font-weight: bold;
        color: var(--text-primary);
    }

    .search-input {
        width: 90%;
    }

    .taxonomy-selectors {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        width: 100%;
    }

    .tax-select {
        flex: 1;
        cursor: pointer;
    }

    .divider {
        color: var(--text-secondary);
        font-size: 0.8rem;
    }

    .search-btn {
        background-color: var(--accent-blue);
        color: white;
        font-weight: bold;
        border: none;
        cursor: pointer;
        transition: background-color 0.2s;
        min-width: 80px;
    }

    .search-btn:hover {
        background-color: var(--accent-hover);
    }

    .autocomplete-wrapper { 
        width: 100%;
        position: relative;
    }

    .suggestions-list {
        position: absolute;
        top: 100%;
        left: 0;
        right: 0;
        background: white;
        border: 1px solid var(--border-light);
        border-radius: 6px;
        box-shadow: var(--shadow-md);
        margin: 4px 0 0 0;
        padding: 0;
        list-style: none;
        z-index: 100;
        max-height: 200px;
        overflow-y: auto;
    }

    .suggestions-list li {
        padding: 0.75rem 1rem;
        cursor: pointer;
        border-bottom: 1px solid var(--bg-muted);
        color: var(--text-primary);
    }

    .suggestions-list li:last-child {
        border-bottom: none;
    }

    .suggestion-btn {
        width: 100%; text-align: left; padding: 0.75rem 1rem; background: transparent;
        border: none; font-size: 1rem; color: var(--text-primary); cursor: pointer; font-family: inherit;
    }
  
    .suggestions-list li.focused .suggestion-btn,
    .suggestion-btn:hover, 
    .suggestion-btn:focus {
        background-color: var(--bg-muted);
        color: var(--accent-blue);
        outline: none;
    }
    
    :global(.suggestion-btn strong) { color: var(--accent-blue); font-weight: 800; }
</style>