import { Component, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

@Component({
  selector: 'app-search-bar',
  imports: [FormsModule],
  templateUrl: './search-bar.html',
  styleUrl: './search-bar.css',
})
export class SearchBar {
  query = signal('');
  searched = output<string>();

  onSearch() {
    const q = this.query().trim();
    if (q) this.searched.emit(q);
  }

  onKeyDown(event: KeyboardEvent) {
    if (event.key === 'Enter') this.onSearch();
  }
}
