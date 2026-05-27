<script lang="ts">
    import { Network } from 'vis-network';
    import { DataSet } from 'vis-data';
    import type { GraphData } from '$lib/utils/graph';

    let { graphData, focusedWords=[], onNodeClick } = $props<{
        graphData: GraphData;
        focusedWords?: string[];
        onNodeClick?: (nodeId: string) => void;
    }>();

    // 캔버스가 마운트 될 DOM element 참조
    let container: HTMLDivElement;
    let networkInstance: Network | undefined;
    
    let nodesData = new DataSet<any>();
    let edgesData = new DataSet<any>();

    let minZoomScale = 0.1;

    // 화면 마운트 시 캔버스 초기화
    $effect(() => {
        if (!container)
            return;

        const options = {
            physics: {
                solver: 'barnesHut',
                barnesHut: {
                    gravitationalConstant: -2000, // 노드 간의 기본 척력 (음수: 밀어냄)
                    centralGravity: 0.1, // 화면 중앙으로 당기는 힘 (흩어짐 방지)
                    springLength: 120, // 엣지 기본 길이
                },
                stabilization: {
                    iterations: 150
                }
            },
            interaction: {
                hover: true,
                zoomView: true,
                tooltipDelay: 10
            }
        };

        // Vis.js 네트워크 인스턴스 생성 및 렌더링
        networkInstance = new Network(container, {nodes: nodesData, edges: edgesData}, options);

        networkInstance.once("stabilizationIterationsDone", () => {
            networkInstance?.setOptions({
                physics: {enable: false}
            });

            networkInstance?.fit();
            minZoomScale = (networkInstance?.getScale() || 0.1);
        });

        // 최소 크기 지정
        networkInstance.on("zoom", (params) => {
            if (networkInstance && params.scale < minZoomScale) {
                networkInstance.moveTo({ scale: minZoomScale });
            }
        });

        // 화면을 벗어나지 않게 조정
        networkInstance.on("dragEnd", () => {
            if (!networkInstance) return;
        
            const positions = networkInstance.getPositions();
            const xVals = Object.values(positions).map((p: any) => p.x);
            const yVals = Object.values(positions).map((p: any) => p.y);
            if (xVals.length === 0) return;

            const minX = Math.min(...xVals);
            const maxX = Math.max(...xVals);
            const minY = Math.min(...yVals);
            const maxY = Math.max(...yVals);

            const pos = networkInstance.getViewPosition();
            let snappedX = pos.x;
            let snappedY = pos.y;
            let needsSnap = false;

            const padding = 300; 

            if (pos.x > maxX + padding) {
                snappedX = maxX + padding;
                needsSnap = true;
            } else if (pos.x < minX - padding) {
                snappedX = minX - padding;
                needsSnap = true;
            }

            if (pos.y > maxY + padding) {
                snappedY = maxY + padding;
                needsSnap = true;
            } else if (pos.y < minY - padding) {
                snappedY = minY - padding;
                needsSnap = true;
            }

            if (needsSnap) {
                networkInstance.moveTo({
                position: { x: snappedX, y: snappedY },
                animation: { duration: 300, easingFunction: 'easeOutQuart' as const }
                });
            }
        });
    
        if (onNodeClick) {
            networkInstance.on('click', (params: any) => {
                onNodeClick(params.nodes.length > 0 ? params.nodes[0] : '');
            });
        }

        return () => {
            if (networkInstance) {
                networkInstance.destroy();
                networkInstance = undefined;
            }
        };
    });

    // graphData가 들어오거나 변경될 때마다 실행
    $effect(() => {
        if (!networkInstance || !graphData)
            return;

        nodesData.update(graphData.nodes);
        edgesData.update(graphData.edges);
    });

    // 검색 시 카메라 이동
    $effect(() => {
        if (!networkInstance) return;

        const targetWords = focusedWords;

        const animationOptions = {
            duration: 800,
            easingFunction: 'easeInOutQuad' as const
        };

        if (targetWords.length === 1) {
            networkInstance.focus(targetWords[0], {
                scale: 1.2,
                animation: animationOptions
            });
        } else if (targetWords.length > 1) {
            networkInstance.fit({
                nodes: targetWords,
                animation: animationOptions
            });
        }
    });

</script>

<div bind:this={container} class="network-container"></div>

<style>
    .network-container {
        width: 100%;
        height: 80vh;
        border: 1px solid var(--border-light);
        border-radius: 12px;
        background-color: var(--bg-main);
        box-shadow: var(--shadow-md);
    }
</style>