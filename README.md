# Search Engine — Project Documentation

<p align="center">
  <img src="assets/preview.png" alt="Search Engine Preview" width="800"/>
</p>

**Author:** Julio Otero  
**Stack:** Rust · Node.js / TypeScript · Angular  
**Type:** Monorepo — Full Stack Search Engine

---

## Table of Contents

1. [Project Overview](#1-project-overview)
2. [Architecture](#2-architecture)
3. [Repository Structure](#3-repository-structure)
4. [Technologies](#4-technologies)
5. [Components](#5-components)
   - [Crawler](#51-crawler-rust)
   - [Indexer](#52-indexer-rust)
   - [Search Core](#53-search-core-rust)
   - [API](#54-api-nodejs--typescript)
   - [Frontend](#55-frontend-angular)
6. [Data Flow](#6-data-flow)
7. [Ranking Algorithm — BM25](#7-ranking-algorithm--bm25)
8. [Getting Started](#8-getting-started)
   - [Prerequisites](#81-prerequisites)
   - [Running Locally](#82-running-locally)
   - [Running with Docker](#83-running-with-docker)
9. [Scripts](#9-scripts)
10. [API Reference](#10-api-reference)


---

## 1. Project Overview

This project is a **fully functional mini search engine** built from scratch, inspired by Google Search

The engine is capable of:

- **Crawling** web pages concurrently using async Rust
- **Parsing** and cleaning HTML content into plain text
- **Indexing** content using an inverted index data structure
- **Ranking** search results using the **BM25** algorithm
- **Serving** queries via a REST API built with Node.js and Express
- **Displaying** results through a modern Angular frontend with autocomplete support

---

## 2. Architecture

The system follows a pipeline architecture where each stage feeds into the next:

```
Web Pages
    ↓
Crawler (Rust)          — fetches and parses HTML concurrently
    ↓
data/pages.json         — raw page data stored as JSON
    ↓
Indexer (Rust)          — tokenizes content and builds inverted index
    ↓
data/index.json         — inverted index stored as JSON
    ↓
Search Core (Rust)      — processes queries and ranks results with BM25
    ↓
API (Node.js)           — exposes search via HTTP REST endpoints
    ↓
Frontend (Angular)      — user interface with search bar and autocomplete
```

Each component is **independently deployable** and communicates through well-defined interfaces — either JSON files on disk or HTTP endpoints.

---

## 3. Repository Structure

```
search-engine/
│
├── services/
│   ├── crawler/            # Rust — async web crawler
│   ├── indexer/            # Rust — inverted index builder
│   ├── search-core/        # Rust — BM25 query engine
│   └── api/                # Node.js / TypeScript — REST API
│
├── apps/
│   └── frontend/           # Angular 21 — search UI
│
├── data/
│   ├── pages.json          # Crawled page content
│   └── index.json          # Inverted index
│
├── scripts/
│   └── crawl.ps1           # PowerShell script to crawl & re-index
│
├── Cargo.toml              # Rust workspace
└── docker-compose.yml
```

The project uses a **Cargo workspace** at the root level, which means all three Rust services share a single `target/` directory and can be compiled together with a single `cargo build` command.

---

## 4. Technologies

| Layer | Technology | Purpose |
|---|---|---|
| Crawling & Indexing | Rust 1.94+ | Performance-critical systems programming |
| Async Runtime | Tokio | Concurrent HTTP requests in the crawler |
| HTTP Client | reqwest | Fetching web pages |
| HTML Parsing | scraper | Extracting text and links from HTML |
| CLI Arguments | clap | Command-line interfaces for Rust binaries |
| Serialization | serde / serde_json | Reading and writing JSON data |
| REST API | Node.js + Express 5 | HTTP server exposing search endpoints |
| API Language | TypeScript | Type-safe backend development |
| Frontend | Angular 21 | Modern reactive search interface |
| Containerization | Docker + Docker Compose | Reproducible deployment |

---

## 5. Components

### 5.1 Crawler (Rust)

**Location:** `services/crawler/`

The crawler is responsible for visiting web pages, extracting their text content, collecting outbound links, and saving everything to disk. It operates **concurrently** using Tokio's async runtime and a semaphore to control the maximum number of simultaneous HTTP requests.

**Key design decisions:**

- Uses a `HashSet<String>` wrapped in `Arc<Mutex<>>` to track visited URLs across concurrent tasks, preventing duplicate crawls
- Implements **same-domain filtering** — links that point to external domains are discarded, keeping the crawl focused
- Supports configurable **depth** and **max pages** parameters to prevent runaway crawls
- The storage layer performs **deduplication by URL** — re-running the crawler on the same seed will only add new pages, not duplicate existing ones

**How to run:**

```bash
cargo run -p crawler -- \
  --url "https://en.wikipedia.org/wiki/Rust_(programming_language)" \
  --depth 1 \
  --max-pages 50 \
  --concurrent 5 \
  --output "./data/pages.json"
```

**Output format (`data/pages.json`):**

```json
[
  {
    "url": "https://en.wikipedia.org/wiki/Rust_(programming_language)",
    "title": "Rust (programming language) - Wikipedia",
    "content": "Rust is a multi-paradigm, general-purpose programming language...",
    "depth": 0
  }
]
```

---

### 5.2 Indexer (Rust)

**Location:** `services/indexer/`

The indexer reads the crawled pages and builds an **inverted index** — a data structure that maps each unique word (token) to the list of document IDs that contain it. This is the core data structure that enables fast search queries.

**Tokenization pipeline:**

```
Raw text → lowercase → remove punctuation → split into words
        → filter short words (≤ 2 chars) → remove stopwords → tokens
```

Stopwords are common English words like "the", "is", "and" that carry no search relevance and would otherwise inflate the index unnecessarily.

**How to run:**

```bash
cargo run -p indexer -- \
  --input "./data/pages.json" \
  --output "./data/index.json"
```

**Output format (`data/index.json`):**

```json
{
  "rust": [0, 3, 7, 12],
  "programming": [0, 1, 3, 5, 7],
  "ownership": [0, 3],
  "javascript": [1, 2, 5]
}
```

Each key is a token and each value is a sorted, deduplicated list of document indices corresponding to positions in `pages.json`.

---

### 5.3 Search Core (Rust)

**Location:** `services/search-core/`

The search core is the brain of the engine. Given a user query, it tokenizes it, looks up candidate documents in the inverted index, and ranks them using the **BM25** algorithm. It exposes a CLI interface that the Node.js API calls as a child process.

**Query processing steps:**

1. Tokenize the query using the same pipeline as the indexer
2. Look up each token in the inverted index to get candidate document IDs
3. Score each candidate document using BM25
4. Sort results by score (descending)
5. Print the top N results to stdout in a structured format

**How to run:**

```bash
cargo run -p search-core -- \
  --query "rust programming" \
  --pages "./data/pages.json" \
  --index "./data/index.json" \
  --top 10
```

**Example output:**

```
Searching: "rust programming"
Tokens: ["rust", "programming"]

Results (top 10):

1. [score: 8.2698] Rust (programming language) - Wikipedia
   https://en.wikipedia.org/wiki/Rust_(programming_language)

2. [score: 3.1142] The Rust Programming Language - doc.rust-lang.org
   https://doc.rust-lang.org/book/
```

---

### 5.4 API (Node.js / TypeScript)

**Location:** `services/api/`

The API layer exposes the search engine over HTTP using Express 5. It acts as a bridge between the frontend and the Rust search core — receiving HTTP requests, invoking the compiled Rust binary as a child process, parsing its stdout output, and returning structured JSON responses.

**Communication with Rust:**

The API uses Node.js `child_process.execFile()` to run the `search-core` binary. This approach was chosen for its simplicity — no FFI bindings or gRPC setup required. The binary path and data file paths are configurable via environment variables, making the setup work both locally and inside Docker containers.

**Environment variables:**

| Variable | Description | Default (local dev) |
|---|---|---|
| `BINARY_PATH` | Path to the search-core binary | `../target/release/search-core.exe` |
| `PAGES_PATH` | Path to pages.json | `../data/pages.json` |
| `INDEX_PATH` | Path to index.json | `../data/index.json` |

**How to run:**

```bash
cd services/api
npm run dev       # development with ts-node
npm run build     # compile TypeScript
npm start         # run compiled output
```

---

### 5.5 Frontend (Angular)

**Location:** `apps/frontend/`

The frontend is a modern Angular 21 single-page application

**Components:**

- **`SearchBar`** — input field with debounced autocomplete. Emits a `searched` event when the user submits a query
- **`Results`** — displays ranked results or appropriate empty states (loading, no results)

**Key Angular patterns used:**

- `signal<T>()` for all reactive state (results, query, loading)
- `input<T>()` for typed component inputs
- `output<T>()` for typed component outputs
- `inject()` for dependency injection without constructor boilerplate
- `@if` / `@for` for template control flow (no NgIf/NgFor directives)

**Autocomplete behavior:**

- Triggers after 2+ characters are typed
- Uses a 300ms debounce to avoid spamming the API
- Fetches suggestions from the `/autocomplete` endpoint
- Displays up to 5 suggestions in a dropdown
- Pressing `Escape` closes the dropdown

---

## 6. Data Flow

Here is a complete walkthrough of what happens when a user searches for "rust programming":

```
1. User types "rust programming" in the search bar
2. Angular calls GET http://localhost:3000/search?q=rust+programming
3. Express receives the request
4. Node.js spawns: search-core --query "rust programming" --pages ... --index ...
5. search-core tokenizes: ["rust", "programming"]
6. search-core looks up tokens in index.json → finds candidate doc IDs
7. search-core scores each candidate with BM25
8. search-core prints ranked results to stdout
9. Node.js parses stdout and builds JSON response
10. Angular receives results and renders them
```

---

## 7. Ranking Algorithm — BM25

BM25 (Best Match 25) is the industry-standard ranking function used by Elasticsearch, Apache Solr, and most modern search engines. It improves on TF-IDF by **normalizing for document length**, which prevents long documents from unfairly outranking shorter but more relevant ones.

**Formula:**

```
score(D, Q) = Σ IDF(qi) × [ TF(qi, D) × (k1 + 1) ] / [ TF(qi, D) + k1 × (1 - b + b × |D| / avgdl) ]
```

**Parameters used:**

| Parameter | Value | Meaning |
|---|---|---|
| `k1` | 1.2 | Controls term frequency saturation |
| `b` | 0.75 | Controls document length normalization |

**How it works in practice:**

- A document that mentions "rust" 10 times in 100 words scores higher than one that mentions it 10 times in 10,000 words
- Rare terms (appearing in few documents) get a higher IDF weight than common terms
- The `k1` parameter ensures that beyond a certain frequency, additional occurrences of a term have diminishing returns

---

## 8. Getting Started

### 8.1 Prerequisites

| Tool | Minimum Version |
|---|---|
| Rust + Cargo | 1.75 |
| Node.js | 18 |
| Angular CLI | 17 |
| Docker | 24 (optional) |

### 8.2 Running Locally

**Step 1 — Clone and build all Rust services:**

```bash
git clone <repo-url>
cd search-engine
cargo build --release
```

**Step 2 — Crawl and index content:**

```powershell
# Windows
.\scripts\crawl.ps1
```

This will crawl all configured seed URLs, save pages to `data/pages.json`, and build the index at `data/index.json`.

**Step 3 — Start the API:**

```bash
cd services/api
npm install
npm run dev
# API running on http://localhost:3000
```

**Step 4 — Start the frontend:**

```bash
cd apps/frontend
npm install
ng serve
# Frontend running on http://localhost:4200
```

### 8.3 Running with Docker

```bash
# Build and start all services
docker compose up --build

# Frontend → http://localhost:4200
# API      → http://localhost:3000
```

> **Note:** Before running with Docker, make sure `data/pages.json` and `data/index.json` are populated by running `scripts/crawl.ps1` at least once locally.

---

## 9. Scripts

### `scripts/crawl.ps1`

A PowerShell automation script that orchestrates the full crawl and re-index pipeline.

**What it does:**

1. Clears existing `pages.json` and `index.json`
2. Iterates through a list of seed URLs
3. Runs the crawler binary for each URL with the configured depth and concurrency
4. Runs the indexer to rebuild the index from all crawled pages

**Configuration (edit at the top of the file):**

```powershell
$DEPTH      = 2     # How many link levels deep to crawl
$MAX_PAGES  = 50    # Maximum pages per seed URL
$CONCURRENT = 5     # Simultaneous HTTP requests
```

**Seed URL categories included:**

- Wikipedia articles on programming languages (Rust, Python, JavaScript, TypeScript, Go, C++, Kotlin, Swift)
- Wikipedia articles on technology topics (Docker, Linux, Machine Learning, AI, Cloud Computing, DevOps)
- Official Rust Book chapters (`doc.rust-lang.org`)
- Official Python Tutorial pages (`docs.python.org`)
- MDN Web Docs (JavaScript, CSS, HTML)
- dev.to topic pages (rust, python, javascript, docker, webdev)

---

## 10. API Reference

**Base URL:** `http://localhost:3000`

### `GET /health`

Returns the health status of the API service.

**Response:**
```json
{
  "status": "ok",
  "service": "search-engine-api"
}
```

---

### `GET /search?q={query}`

Executes a full-text search and returns ranked results.

**Parameters:**

| Parameter | Type | Required | Description |
|---|---|---|---|
| `q` | string | Yes | The search query |

**Example request:**
```
GET /search?q=rust+programming
```

**Example response:**
```json
{
  "query": "rust programming",
  "results": [
    {
      "rank": 1,
      "score": 8.2698,
      "title": "Rust (programming language) - Wikipedia",
      "url": "https://en.wikipedia.org/wiki/Rust_(programming_language)"
    }
  ]
}
```

---

### `GET /autocomplete?q={prefix}`

Returns token suggestions based on a prefix string. Requires at least 2 characters. Returns up to 5 suggestions.

**Parameters:**

| Parameter | Type | Required | Description |
|---|---|---|---|
| `q` | string | Yes | The prefix to autocomplete (min 2 chars) |

**Example request:**
```
GET /autocomplete?q=ru
```

**Example response:**
```json
{
  "suggestions": ["ruby", "ruffle", "rules", "rumbul", "run"]
}
```
