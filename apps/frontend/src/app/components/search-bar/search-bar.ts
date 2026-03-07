import { Component, inject, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { SearchService } from '../../services/search';

@Component({
  selector: 'app-search-bar',
  imports: [FormsModule],
  templateUrl: './search-bar.html',
  styleUrl: './search-bar.css',
})
export class SearchBar {
  private searchService = inject(SearchService);

  query = signal('');
  searched = output<string>();
  suggestions = signal<string[]>([]);
  showSuggestions = signal(false);

  private debounceTimer: ReturnType<typeof setTimeout> | null = null;

  onInput() {
    const q = this.query().trim();

    if (this.debounceTimer) clearTimeout(this.debounceTimer);

    if (q.length < 2) {
      this.suggestions.set([]);
      this.showSuggestions.set(false);
      return;
    }

    this.debounceTimer = setTimeout(() => {
      this.searchService.autocomplete(q).subscribe({
        next: (res) => {
          this.suggestions.set(res.suggestions);
          this.showSuggestions.set(res.suggestions.length > 0);
        },
        error: () => {
          this.suggestions.set([]);
          this.showSuggestions.set(false);
        }
      });
    }, 300);
  }

  selectSuggestion(suggestion: string) {
    this.query.set(suggestion);
    this.showSuggestions.set(false);
    this.searched.emit(suggestion);
  }

  onSearch() {
    const q = this.query().trim();
    this.showSuggestions.set(false);
    if (q) this.searched.emit(q);
  }

  onKeyDown(event: KeyboardEvent) {
    if (event.key === 'Enter') this.onSearch();
    if (event.key === 'Escape') this.showSuggestions.set(false);
  }
}
