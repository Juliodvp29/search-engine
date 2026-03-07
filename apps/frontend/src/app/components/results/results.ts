import { Component, input } from '@angular/core';
import { DecimalPipe } from '@angular/common';
import { SearchResult } from '../../services/search';

@Component({
  selector: 'app-results',
  imports: [DecimalPipe],
  templateUrl: './results.html',
  styleUrl: './results.css',
})
export class Results {
  results = input<SearchResult[]>([]);
  query = input<string>('');
  loading = input<boolean>(false);
}
