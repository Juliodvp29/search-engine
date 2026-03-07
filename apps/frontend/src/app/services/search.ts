import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { Observable } from 'rxjs';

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

@Injectable({
  providedIn: 'root',
})
export class SearchService {

  private http = inject(HttpClient);
  private apiUrl = 'http://localhost:3000';

  search(query: string): Observable<SearchResponse> {
    return this.http.get<SearchResponse>(`${this.apiUrl}/search`, {
      params: { q: query }
    });
  }
}
