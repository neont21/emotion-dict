<script lang="ts">
    import type { Emotion } from '$lib/generated/emotion_search';

    // 선택된 감정 데이터
    let { selectedEmotion } = $props<{ selectedEmotion: Emotion | null}>();

    // 백엔드의 -1.0 ~ 1.0 값을 CSS 위치인 0% ~ 100% 로 변환하는 헬퍼 함수
    function getPos(value: number) {
        return ((value + 1) / 2) * 100;
    }
</script>

<aside class="detail-panel">
    {#if selectedEmotion}
        <h2 class="title">{selectedEmotion.word}</h2>
        <div class="tag">{selectedEmotion.taxonomyPath}</div>

        <div class="section">
            <h3>사전적 정의</h3>
            <p>{selectedEmotion.definition || '등록된 정의가 없습니다.'}</p>
        </div>
        {#if selectedEmotion.vaVector && selectedEmotion.vaVector.length === 2}
            <div class="section">
                <h3>감정 위치 나침반</h3>
                <div class="va-map-container">
                    <div class="va-map">
                        <div class="axis-x"></div>
                        <div class="axis-y"></div>
                        
                        <span class="label top">흥분(고각성)</span>
                        <span class="label bottom">차분(저각성)</span>
                        <span class="label left">불쾌</span>
                        <span class="label right">유쾌</span>
                        
                        <div 
                            class="emotion-dot" 
                            style="left: {getPos(selectedEmotion.vaVector[0])}%; bottom: {getPos(selectedEmotion.vaVector[1])}%;"
                        ></div>
                    </div>
                </div>
            
                <div class="va-description">
                    이 감정은 
                    <strong>{selectedEmotion.vaVector[0] >= 0 ? '긍정적(유쾌)' : '부정적(불쾌)'}</strong>이며, 
                    에너지 수준이 
                    <strong>{selectedEmotion.vaVector[1] >= 0 ? '높은(흥분)' : '낮은(차분)'}</strong> 상태입니다.
                </div>
            </div>
        {/if}
    {:else}
        <div class="empty-state">
            <p>노드를 클릭하면<br>상세 정보가 표시됩니다.</p>
        </div>
    {/if}

<div class="source-attribution">
    <strong>데이터 출처 (Data Source)</strong><br />
    이 서비스의 감정 벡터 및 정의는 다음 연구를 기반으로 구성되었습니다.<br />
    <a href="https://accesson.kr/ksppa/assets/pdf/14556/journal-19-1-109.pdf" 
       target="_blank" 
       rel="noopener noreferrer">
        민경환 외 (2005). 한국어 감정단어의 목록 작성과 차원 탐색.<br />
        한국심리학회지: 사회 및 성격, 19(1), 109-129.
    </a>
</div>
</aside>


<style>
    .detail-panel {
        width: 300px;
        background-color: var(--bg-panel);
        border: 1px solid var(--border-light);
        border-radius: 12px;
        padding: 1.5rem;
        box-shadow: var(--shadow-md);
        overflow-y: auto;
    }

    .title {
        margin: 0 0 0.5rem 0;
        font-size: 1.5rem;
        color: var(--text-primary);
    }

    .tag {
        display: inline-block;
        background-color: var(--border-light);
        color: var(--text-secondary);
        padding: 0.25rem, 0.5rem;
        border-radius: 4px;
        font-size: 0.875rem;
        margin-bottom: 1.5rem;
    }
    
    .section {
        margin-bottom: 1.5rem;
    }

    .section h3 {
        font-size: 1rem;
        margin-bottom: 0.5rem;
        color: var(--text-secondary);
    }

    .section p {
        line-height: 1.5;
        margin: 0;
    }

    .label {
        display: block;
        font-size: 0.875rem;
        color: var(--text-secondary);
        margin-bottom: 0.5rem;
    }

    .empty-state {
        height: 100%;
        display: flex;
        align-items: center;
        justify-content: center;
        text-align: center;
        color: var(--text-secondary);
    }

    .va-map-container {
        width: 100%;
        aspect-ratio: 1 / 1;
        background-color: #f8fafc;
        border: 1px solid #e2e8f0;
        border-radius: 8px;
        position: relative;
        margin-bottom: 1rem;
        overflow: hidden;
    }

    .va-map {
        position: absolute;
        top: 15%; left: 15%; right: 15%; bottom: 15%;
    }

    .axis-x {
        position: absolute;
        top: 50%;
        left: 0;
        width: 100%;
        height: 1px;
        background-color: #cbd5e1;
    }

    .axis-y {
        position: absolute;
        top: 0;
        left: 50%;
        width: 1px;
        height: 100%;
        background-color: #cbd5e1;
    }

    .label {
        position: absolute;
        font-size: 0.7rem; color:
        #94a3b8; font-weight: bold;
    }

    .label.top {
        top: -15%;
        left: 50%;
        transform: translateX(-50%);
    }

    .label.bottom {
        bottom: -15%;
        left: 50%;
        transform: translateX(-50%);
    }

    .label.left {
        left: -15%;
        top: 50%;
        transform: translateY(-50%);
    }
    
    .label.right {
        right: -15%;
        top: 50%;
        transform: translateY(-50%);
    }

    .emotion-dot {
        position: absolute;
        width: 12px;
        height: 12px;
        background-color: #ffb300;
        border: 2px solid white;
        border-radius: 50%;
        transform: translate(-50%, 50%);
        box-shadow: 0 0 8px rgba(255, 179, 0, 0.6);
        transition: all 0.3s ease-out;
    }

    .va-description {
        font-size: 0.9rem;
        color: var(--text-primary);
        background-color: var(--bg-muted, #f1f5f9);
        padding: 0.75rem;
        border-radius: 6px;
        line-height: 1.5;
    }

    .va-description strong {
        color: var(--accent-blue, #4a90e2);
    }

    .source-attribution {
        margin-top: 2rem;
        padding-top: 1rem;
        border-top: 1px dashed var(--border-light);
        font-size: 0.75rem;
        line-height: 1.5;
        color: var(--text-muted);
        text-align: left;
    }

    .source-attribution strong {
        color: var(--text-secondary);
        font-weight: 600;
    }

    .source-attribution a {
        color: var(--color-primary);
        text-decoration: none;
        transition: opacity 0.2s;
    }

    .source-attribution a:hover {
        text-decoration: underline;
        opacity: 0.8;
    }
</style>