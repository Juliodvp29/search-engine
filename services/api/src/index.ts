import express, { Request, Response } from "express";
import { runSearch } from "./search";

const app = express();
const PORT = 3000;

app.use(express.json());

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

app.listen(PORT, () => {
  console.log(`API running on http://localhost:${PORT}`);
});