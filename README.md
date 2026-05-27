# 감정 네트워크 탐색기

이것은 Rust + Python + gRPC + PostgreSQL 백엔드 실습에서 시작하여, 시각화도 하면 좋을 것 같아서 프론트엔드까지 확장한 김에 배포까지 진행해 본 실습이다.

비상업적인 용도로 실습 코드를 작성한 것이기에 큰 문제는 없을 듯하지만 온라인 배포한 시점에서 저작권 문제가 발생할 수 있다. 논문 저자에게 허가를 구하지 않고 진행한 실습이기에 추후 문제 제기 시 배포를 중단할 수 있다. (저자 본인이라면 neont21@gmail.com 으로 문제 제기 시 조치를 취하도록 하겠다. 제3자의 트롤링을 방지하기 위해 논문에 명시되어 있는 메일 주소로부터 온 문제 제기만 본인으로 간주한다.)

최소한의 반응형은 구현하였으나 서비스 목적이 아니고 백엔드 실습의 연장선으로 시각화를 수행한 것인 만큼 모바일 친화성은 떨어질 수 있다.

## 작업 과정

이 실습은 개발 환경 및 실습 방향이 사전 입력되어 있는 AI Agent를 활용한 학습 과정에서 AI가 작성한 코드에 대해 분석하고 따라해 보고 질문하며 보완하는 과정을 거친 세미-바이브 코딩 작업물이다.

- [다차원 검색을 수행하는 데이터베이스 (1) 환경 구축 및 통신 규약 설정](https://velog.io/@peeeeeter_j/pt-study-35)
- [다차원 검색을 수행하는 데이터베이스 (2) Rust gRPC 엔진](https://velog.io/@peeeeeter_j/pt-study-36)
- [다차원 검색을 수행하는 데이터베이스 (3) FastAPI 게이트웨이](https://velog.io/@peeeeeter_j/pt-study-37)
- [다차원 검색을 수행하는 데이터베이스 (4) SvelteKit 프론트엔드](https://velog.io/@peeeeeter_j/pt-study-38)
- [다차원 검색을 수행하는 데이터베이스 (5) 배포해보기](https://velog.io/@peeeeeter_j/pt-study-39)

## 개발 환경

- BASE
  - OS: macOS
  - Version: 26.3.1
  - Build: 25D771280a
  - Chip: Apple M4 Pro
  - Architecture: arm64
  - Shell: /bin/zsh (vscode)
  - Language: C.UTF-8
  - Brew: Homebrew 5.1.11
- Backend
  - Rust: rustc 1.93.0 (254b59607 2026-01-19)
  - active toolchain: stable-aarch64-apple-darwin
  - Python: (global) Python 3.9.6 / (uv) Python 3.12.13
  - uv: uv 0.11.5 (95eaa68c8 2026-04-08 aarch64-apple-darwin)
  - pip: (global) pip     26.0.1 / (uv) pip     26.0.1
  - PostgreSQL: 18
- Frontend
  - Node: v25.6.1
  - pnpm: 11.2.2
  - SvelteKit: 2.61.0
  - TypeScript: 6.0.3