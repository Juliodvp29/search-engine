# scripts/crawl.ps1
# Script to crawl multiple URLs and re-index

$CRAWLER = ".\target\debug\crawler.exe"
$INDEXER = ".\target\debug\indexer.exe"
$DEPTH = 2
$MAX_PAGES = 50
$CONCURRENT = 5

$URLS = @(
    # Wikipedia - Languages
    "https://en.wikipedia.org/wiki/Rust_(programming_language)",
    "https://en.wikipedia.org/wiki/Python_(programming_language)",
    "https://en.wikipedia.org/wiki/JavaScript",
    "https://en.wikipedia.org/wiki/TypeScript",
    "https://en.wikipedia.org/wiki/Go_(programming_language)",
    "https://en.wikipedia.org/wiki/C%2B%2B",
    "https://en.wikipedia.org/wiki/Kotlin_(programming_language)",
    "https://en.wikipedia.org/wiki/Swift_(programming_language)",

    # Wikipedia - Technology
    "https://en.wikipedia.org/wiki/Web_development",
    "https://en.wikipedia.org/wiki/Docker_(software)",
    "https://en.wikipedia.org/wiki/Linux",
    "https://en.wikipedia.org/wiki/Database",
    "https://en.wikipedia.org/wiki/Machine_learning",
    "https://en.wikipedia.org/wiki/Artificial_intelligence",
    "https://en.wikipedia.org/wiki/Computer_science",
    "https://en.wikipedia.org/wiki/Algorithm",
    "https://en.wikipedia.org/wiki/Data_structure",
    "https://en.wikipedia.org/wiki/Operating_system",
    "https://en.wikipedia.org/wiki/Cloud_computing",
    "https://en.wikipedia.org/wiki/DevOps",

    # Official Rust Documentation
    "https://doc.rust-lang.org/book/ch01-00-getting-started.html",
    "https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html",
    "https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html",
    "https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html",
    "https://doc.rust-lang.org/book/ch05-00-structs.html",
    "https://doc.rust-lang.org/book/ch06-00-enums.html",

    # Official Python Documentation
    "https://docs.python.org/3/tutorial/introduction.html",
    "https://docs.python.org/3/tutorial/controlflow.html",
    "https://docs.python.org/3/tutorial/datastructures.html",
    "https://docs.python.org/3/tutorial/modules.html",
    "https://docs.python.org/3/tutorial/classes.html",

    # MDN Web Docs
    "https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Introduction",
    "https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Functions",
    "https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Loops_and_iteration",
    "https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_flexible_box_layout",
    "https://developer.mozilla.org/en-US/docs/Web/HTML/Element",

    # dev.to
    "https://dev.to/t/rust",
    "https://dev.to/t/python",
    "https://dev.to/t/javascript",
    "https://dev.to/t/typescript",
    "https://dev.to/t/docker",
    "https://dev.to/t/linux",
    "https://dev.to/t/webdev",
    "https://dev.to/t/machinelearning"
)

Write-Host "Starting crawl of $($URLS.Count) URLs..." -ForegroundColor Cyan
Write-Host "Depth: $DEPTH | Max pages per URL: $MAX_PAGES | Concurrent: $CONCURRENT`n" -ForegroundColor Gray

Write-Host "Limpiando datos anteriores..." -ForegroundColor Gray
'[]' | Set-Content ".\data\pages.json"
'{}' | Set-Content ".\data\index.json"

$total = $URLS.Count
$current = 0

foreach ($url in $URLS) {
    $current++
    Write-Host "[$current/$total] Crawling: $url" -ForegroundColor Yellow
    & $CRAWLER --url $url --depth $DEPTH --max-pages $MAX_PAGES --concurrent $CONCURRENT --output ".\data\pages.json"
    Write-Host ""
}

Write-Host "Re-indexing..." -ForegroundColor Cyan
& $INDEXER --input ".\data\pages.json" --output ".\data\index.json"

Write-Host "`nDone!" -ForegroundColor Green