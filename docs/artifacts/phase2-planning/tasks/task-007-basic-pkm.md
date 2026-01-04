# Task 007: Build Basic PKM (Notes, Search)

**ID**: TASK-007  
**Status**: Not Started  
**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 12 hours  
**Actual Effort**: [To be filled during implementation]

---

## Description

Build basic Personal Knowledge Management (PKM) features: note viewing, editing, searching, and organizing. Create UI for interacting with notes synced from Obsidian.

## Dependencies

**Blocks**: TASK-012 (LLM Integration), TASK-015 (Task Management)  
**Blocked By**: TASK-005 (Database Setup), TASK-006 (Obsidian Watcher)

## Deliverables

- [ ] Note list view with sorting/filtering
- [ ] Note detail view with markdown rendering
- [ ] Search interface with full-text search
- [ ] Tag filtering and management
- [ ] Favorites system
- [ ] Recent notes tracking
- [ ] Basic statistics (word count, note count)

## Acceptance Criteria

### Note List View
- [ ] Display all notes with title, preview, date
- [ ] Sort by: date created, date modified, title, favorites
- [ ] Filter by: tags, favorites, date range
- [ ] Pagination or virtual scrolling for performance
- [ ] Quick actions: favorite, delete

### Note Detail View
- [ ] Render markdown with syntax highlighting
- [ ] Display metadata (tags, dates, word count)
- [ ] Show wikilinks as clickable links
- [ ] Open source file in Obsidian (if available)
- [ ] Copy note content

### Search
- [ ] Full-text search across all notes
- [ ] Search as you type (debounced)
- [ ] Highlight search terms in results
- [ ] Search in titles and content
- [ ] Display relevance ranking

### Organization
- [ ] Tag cloud/list view
- [ ] Filter notes by tag
- [ ] Mark notes as favorites
- [ ] Track recently accessed notes
- [ ] Basic statistics dashboard

## Technical Notes

### Note List Component

```typescript
// src/components/NoteList.ts
import { invoke } from '@tauri-apps/api/core';

interface Note {
  id: number;
  title: string;
  content: string;
  created_at: number;
  updated_at: number;
  is_favorite: boolean;
  word_count: number;
}

export class NoteList {
  private notes: Note[] = [];
  private container: HTMLElement;
  
  constructor(containerId: string) {
    this.container = document.getElementById(containerId)!;
    this.loadNotes();
  }
  
  async loadNotes() {
    try {
      this.notes = await invoke<Note[]>('list_notes');
      this.render();
    } catch (error) {
      console.error('Failed to load notes:', error);
    }
  }
  
  render() {
    this.container.innerHTML = this.notes.map(note => `
      <div class="note-item" data-id="${note.id}">
        <h3>${this.escapeHtml(note.title)}</h3>
        <p class="preview">${this.getPreview(note.content)}</p>
        <div class="meta">
          <span>${this.formatDate(note.updated_at)}</span>
          <span>${note.word_count} words</span>
          <button class="favorite ${note.is_favorite ? 'active' : ''}"
                  onclick="noteList.toggleFavorite(${note.id})">
            ★
          </button>
        </div>
      </div>
    `).join('');
  }
  
  getPreview(content: string, length: number = 150): string {
    const text = content.replace(/[#*_`]/g, '').trim();
    return text.length > length ? text.substring(0, length) + '...' : text;
  }
  
  async toggleFavorite(id: number) {
    const note = this.notes.find(n => n.id === id);
    if (note) {
      note.is_favorite = !note.is_favorite;
      await invoke('update_note', { note });
      this.render();
    }
  }
}
```

### Search Component

```typescript
// src/components/Search.ts
export class Search {
  private searchInput: HTMLInputElement;
  private resultsContainer: HTMLElement;
  private debounceTimer: number | null = null;
  
  constructor() {
    this.searchInput = document.getElementById('search-input') as HTMLInputElement;
    this.resultsContainer = document.getElementById('search-results')!;
    
    this.searchInput.addEventListener('input', () => this.handleInput());
  }
  
  handleInput() {
    if (this.debounceTimer) {
      clearTimeout(this.debounceTimer);
    }
    
    this.debounceTimer = setTimeout(() => {
      this.performSearch(this.searchInput.value);
    }, 300);
  }
  
  async performSearch(query: string) {
    if (query.length < 2) {
      this.resultsContainer.innerHTML = '';
      return;
    }
    
    try {
      const results = await invoke<Note[]>('search_notes', { query });
      this.displayResults(results, query);
    } catch (error) {
      console.error('Search failed:', error);
    }
  }
  
  displayResults(results: Note[], query: string) {
    if (results.length === 0) {
      this.resultsContainer.innerHTML = '<p>No results found</p>';
      return;
    }
    
    this.resultsContainer.innerHTML = results.map(note => `
      <div class="search-result" onclick="viewNote(${note.id})">
        <h4>${this.highlightQuery(note.title, query)}</h4>
        <p>${this.highlightQuery(this.getSnippet(note.content, query), query)}</p>
      </div>
    `).join('');
  }
  
  highlightQuery(text: string, query: string): string {
    const regex = new RegExp(`(${query})`, 'gi');
    return text.replace(regex, '<mark>$1</mark>');
  }
  
  getSnippet(content: string, query: string, contextLength: number = 100): string {
    const index = content.toLowerCase().indexOf(query.toLowerCase());
    if (index === -1) return content.substring(0, contextLength) + '...';
    
    const start = Math.max(0, index - contextLength / 2);
    const end = Math.min(content.length, index + query.length + contextLength / 2);
    
    return (start > 0 ? '...' : '') + 
           content.substring(start, end) + 
           (end < content.length ? '...' : '');
  }
}
```

### Markdown Renderer

```typescript
// src/lib/markdown.ts
import { marked } from 'marked';

export function renderMarkdown(content: string): string {
  // Configure marked
  marked.setOptions({
    breaks: true,
    gfm: true,
  });
  
  // Convert wikilinks to regular links
  const processedContent = content.replace(
    /\[\[([^\]]+)\]\]/g,
    '<a href="#" class="wikilink" data-target="$1">$1</a>'
  );
  
  return marked.parse(processedContent);
}
```

## Implementation Steps

### Step 1: Note List (4 hours)
1. Create NoteList component
2. Implement sorting and filtering
3. Add favorite toggle
4. Style note items

### Step 2: Note Detail View (3 hours)
1. Create NoteDetail component
2. Integrate markdown renderer
3. Display metadata
4. Add navigation

### Step 3: Search (3 hours)
1. Create Search component
2. Implement debounced search
3. Add result highlighting
4. Style search results

### Step 4: Organization Features (2 hours)
1. Add tag filtering
2. Implement recent notes
3. Create statistics view
4. Polish UI

## Completion Checklist

- [ ] All deliverables checked off
- [ ] All acceptance criteria met
- [ ] Note list working
- [ ] Search functional
- [ ] Markdown rendering correct
- [ ] UI polished
- [ ] Ready for LLM integration (TASK-012)

## Time Tracking

**Estimated**: 12 hours  
**Breakdown**:
- Note list: 4 hours
- Note detail: 3 hours
- Search: 3 hours
- Organization: 2 hours

**Actual**: [To be filled during implementation]

---

**Task Status**: ⏳ **NOT STARTED**  
**Previous Task**: [006: Obsidian Watcher](task-006-obsidian-watcher.md)  
**Next Task**: [008: Swift Learning](task-008-swift-learning.md)  
**Created**: 2026-01-04  
**Last Updated**: 2026-01-04
