import express, { Request, Response } from "express";
import { runSearch } from "./search";
import fs from "fs";
import path from "path";

const app = express();
const PORT = 3000;
const INDEX_PATH = process.env['INDEX_PATH'] ??
    path.resolve(__dirname, "../../../data/index.json");

app.use(express.json());

//cors
app.use((req, res, next) => {
    res.header("Access-Control-Allow-Origin", "*");
    res.header("Access-Control-Allow-Headers", "Content-Type");
    next();
});

// Health check
app.get("/health", (_req: Request, res: Response) => {
    res.json({ status: "ok", service: "search-engine-api" });
});

// Search endpoint
app.get("/search", async (req: Request, res: Response) => {
    const query = req.query.q as string;

    if (!query || query.trim() === "") {
        res.status(400).json({ error: "Query parameter 'q' is required" });
        return;
    }

    try {
        const response = await runSearch(query.trim());
        res.json(response);
    } catch (err) {
        console.error(err);
        res.status(500).json({ error: "Search failed" });
    }
});

// Autocomplete endpoint
app.get("/autocomplete", async (req: Request, res: Response) => {
    const prefix = (req.query.q as string)?.toLowerCase().trim();

    if (!prefix || prefix.length < 2) {
        res.json({ suggestions: [] });
        return;
    }

    try {
        const indexRaw = fs.readFileSync(INDEX_PATH, "utf-8");
        const index = JSON.parse(indexRaw);

        const suggestions = Object.keys(index)
            .filter((token) => token.startsWith(prefix))
            .sort()
            .slice(0, 5);

        res.json({ suggestions });
    } catch {
        res.json({ suggestions: [] });
    }
});

app.listen(PORT, () => {
    console.log(`API running on http://localhost:${PORT}`);
});