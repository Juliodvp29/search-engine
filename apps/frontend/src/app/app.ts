import { Component, inject, signal } from '@angular/core';
import { SearchResult, SearchService } from './services/search';
import { SearchBar } from "./components/search-bar/search-bar";
import { Results } from "./components/results/results";

@Component({
  selector: 'app-root',
  imports: [SearchBar, Results],
  templateUrl: './app.html',
  styleUrl: './app.css'
})
export class App {
  private searchService = inject(SearchService);

  results = signal<SearchResult[]>([]);
  currentQuery = signal('');
  loading = signal(false);

  onSearch(query: string) {
    this.currentQuery.set(query);
    this.loading.set(true);
    this.results.set([]);

    this.searchService.search(query).subscribe({
      next: (response) => {
        this.results.set(response.results);
        this.loading.set(false);
      },
      error: () => {
        this.loading.set(false);
      }
    });
  }
}
