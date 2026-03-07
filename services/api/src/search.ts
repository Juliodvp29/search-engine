import { execFile } from "child_process";
import path from "path";

export interface SearchResult {
    rank: number;
    score: number;
    title: string;
    url: string;
}

export interface SearchResponse {
    query: string;
    results: SearchResult[];
}

// Use environment variables set in docker-compose.yml, fallback to local dev paths
const BINARY_PATH =
    process.env.BINARY_PATH ??
    path.resolve(__dirname, "../../../target/release/search-core.exe");

const PAGES_PATH =
    process.env.PAGES_PATH ??
    path.resolve(__dirname, "../../../data/pages.json");

const INDEX_PATH =
    process.env.INDEX_PATH ??
    path.resolve(__dirname, "../../../data/index.json");

export function runSearch(query: string): Promise<SearchResponse> {
    return new Promise((resolve, reject) => {
        execFile(
            BINARY_PATH,
            [
                "--query", query,
                "--pages", PAGES_PATH,
                "--index", INDEX_PATH,
                "--top", "10",
            ],
            (error, stdout, stderr) => {
                if (error) {
                    reject(new Error(`Search failed: ${stderr}`));
                    return;
                }

                const results = parseOutput(stdout, query);
                resolve(results);
            }
        );
    });
}

function parseOutput(output: string, query: string): SearchResponse {
    const results: SearchResult[] = [];
    const lines = output.split("\n");

    for (const line of lines) {
        // Searches for lines with format: "1. [score: 0.0442] Title"
        const matchResult = line.match(/^(\d+)\.\s+\[score:\s+([\d.]+)\]\s+(.+)/);
        if (matchResult) {
            const rank = parseInt(matchResult[1]);
            const score = parseFloat(matchResult[2]);
            const title = matchResult[3].trim();

            // The URL is on the next line
            const nextLine = lines[lines.indexOf(line) + 1];
            const url = nextLine ? nextLine.trim() : "";

            results.push({ rank, score, title, url });
        }
    }

    return { query, results };
}