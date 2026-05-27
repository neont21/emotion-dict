# /// script
# requires-python = ">=3.12"
# dependencies = [
#     "httpx",
#     "rich",
# ]
# ///

import asyncio
import httpx
from rich.console import Console
from rich.table import Table

console = Console()
BASE_URL = "http://127.0.0.1:8000/api/v1/search"

async def test_vector_search(client: httpx.AsyncClient):
    console.print("\n[bold cyan]1. 벡터(VA) 기반 K-NN 검색 테스트[/bold cyan]")
    payload = {"target_vector": [0.8, 0.8], "limit": 3}
    
    response = await client.post(f"{BASE_URL}/vector", json=payload)
    response.raise_for_status()
    data = response.json()
    
    table = Table(show_header=True, header_style="bold magenta")
    table.add_column("단어")
    table.add_column("V (정서가)")
    table.add_column("A (각성가)")
    table.add_column("분류 경로")
    
    for item in data.get("emotions", []):
        word = item["word"]
        v, a = item["va_vector"]
        path = item["taxonomy_path"]
        table.add_row(word, f"{v:.3f}", f"{a:.3f}", path)
        
    console.print(table)

async def test_taxonomy_search(client: httpx.AsyncClient):
    console.print("\n[bold cyan]2. 계층 분류(ltree) 기반 검색 테스트[/bold cyan]")
    payload = {"path_query": "negative.low_arousal.*", "limit": 3}
    
    response = await client.post(f"{BASE_URL}/taxonomy", json=payload)
    response.raise_for_status()
    data = response.json()
    
    for item in data.get("emotions", []):
        console.print(f" - [bold]{item['word']}[/bold] ({item['taxonomy_path']})")

async def test_text_search(client: httpx.AsyncClient):
    console.print("\n[bold cyan]3. 텍스트(FTS) 의미 기반 검색 테스트[/bold cyan]")
    payload = {"query": "마음이", "limit": 2}
    
    response = await client.post(f"{BASE_URL}/text", json=payload)
    response.raise_for_status()
    data = response.json()
    
    for item in data.get("emotions", []):
        console.print(f" - [bold]{item['word']}[/bold]: {item['definition']}")

async def main():
    console.print("[bold yellow]🚀 FastAPI 게이트웨이 통합 테스트 시작...[/bold yellow]")
    try:
        async with httpx.AsyncClient(timeout=5.0) as client:
            await test_vector_search(client)
            await test_taxonomy_search(client)
            await test_text_search(client)
        console.print("\n[bold green]✅ 모든 API 테스트가 성공적으로 완료되었습니다![/bold green]")
    except httpx.ConnectError:
        console.print("[bold red]❌ 연결 실패: FastAPI 서버가 실행 중인지 확인하세요.[/bold red]")
    except Exception as e:
        console.print(f"[bold red]❌ 테스트 중 오류 발생: {e}[/bold red]")

if __name__ == "__main__":
    asyncio.run(main())