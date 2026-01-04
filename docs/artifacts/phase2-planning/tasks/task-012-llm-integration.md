# Task 012: Integrate LM Studio/Ollama

**ID**: TASK-012  
**Status**: Not Started  
**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 16 hours  
**Actual Effort**: [To be filled during implementation]

---

## Description

Integrate local LLM (LM Studio or Ollama) for AI-powered suggestions and analysis. Enable context-aware AI assistance based on notes, tasks, and conversations.

## Dependencies

**Blocks**: TASK-014 (AI Suggestions)  
**Blocked By**: TASK-007 (Basic PKM)

## Deliverables

- [ ] LM Studio or Ollama integration
- [ ] LLM API client in Rust
- [ ] Context building from notes/tasks
- [ ] Prompt engineering for suggestions
- [ ] Streaming response handling
- [ ] Error handling and fallbacks
- [ ] Configuration UI for LLM settings

## Acceptance Criteria

### LLM Integration
- [ ] **Connection**: Connect to LM Studio or Ollama API
- [ ] **Model Selection**: Support multiple models (Qwen, Llama, etc.)
- [ ] **Streaming**: Handle streaming responses
- [ ] **Context**: Build context from notes and tasks
- [ ] **Prompts**: Effective prompt templates

### API Client
- [ ] **HTTP Client**: Rust HTTP client for LLM API
- [ ] **Request/Response**: Proper serialization/deserialization
- [ ] **Timeout**: Handle slow responses gracefully
- [ ] **Retry Logic**: Retry on transient failures
- [ ] **Error Handling**: User-friendly error messages

### Configuration
- [ ] **Server URL**: Configurable LLM server URL
- [ ] **Model**: Select model from available models
- [ ] **Parameters**: Temperature, max tokens, etc.
- [ ] **Test Connection**: Verify LLM is accessible

## Technical Notes

### LLM API Client

```rust
// src-tauri/src/llm/client.rs
use reqwest::Client;
use serde::{Serialize, Deserialize};
use tokio_stream::StreamExt;

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    max_tokens: i32,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
    finish_reason: Option<String>,
}

pub struct LLMClient {
    client: Client,
    base_url: String,
    model: String,
}

impl LLMClient {
    pub fn new(base_url: String, model: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
            model,
        }
    }
    
    pub async fn chat(&self, messages: Vec<Message>) -> Result<String, String> {
        let request = ChatRequest {
            model: self.model.clone(),
            messages,
            temperature: 0.7,
            max_tokens: 1000,
            stream: false,
        };
        
        let response = self.client
            .post(format!("{}/v1/chat/completions", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;
        
        let chat_response: ChatResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;
        
        Ok(chat_response.choices[0].message.content.clone())
    }
    
    pub async fn chat_stream(
        &self,
        messages: Vec<Message>,
        callback: impl Fn(String)
    ) -> Result<(), String> {
        let request = ChatRequest {
            model: self.model.clone(),
            messages,
            temperature: 0.7,
            max_tokens: 1000,
            stream: true,
        };
        
        let mut stream = self.client
            .post(format!("{}/v1/chat/completions", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?
            .bytes_stream();
        
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("Stream error: {}", e))?;
            let text = String::from_utf8_lossy(&chunk);
            
            // Parse SSE format: data: {...}
            for line in text.lines() {
                if line.starts_with("data: ") {
                    let json = &line[6..];
                    if json == "[DONE]" {
                        break;
                    }
                    
                    if let Ok(delta) = serde_json::from_str::<StreamDelta>(json) {
                        if let Some(content) = delta.choices[0].delta.content {
                            callback(content);
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
}
```

### Context Builder

```rust
// src-tauri/src/llm/context.rs
use crate::db::{Database, notes::Note, tasks::Task};

pub struct ContextBuilder {
    db: Database,
}

impl ContextBuilder {
    pub fn build_context(&self, query: &str) -> Result<Vec<Message>, String> {
        // Search relevant notes
        let notes = Note::search(self.db.connection(), query)
            .map_err(|e| format!("Failed to search notes: {}", e))?;
        
        // Get recent tasks
        let tasks = Task::list_recent(self.db.connection(), 5)
            .map_err(|e| format!("Failed to get tasks: {}", e))?;
        
        // Build context message
        let mut context = String::new();
        
        if !notes.is_empty() {
            context.push_str("## Relevant Notes:\n\n");
            for note in notes.iter().take(3) {
                context.push_str(&format!("### {}\n{}\n\n", note.title, 
                    self.truncate(&note.content, 500)));
            }
        }
        
        if !tasks.is_empty() {
            context.push_str("## Recent Tasks:\n\n");
            for task in &tasks {
                context.push_str(&format!("- [{}] {}\n", task.status, task.title));
            }
        }
        
        Ok(vec![
            Message {
                role: "system".to_string(),
                content: "You are a helpful AI assistant integrated into FocusOn, \
                         a personal knowledge management app. Use the provided context \
                         to give relevant suggestions.".to_string(),
            },
            Message {
                role: "user".to_string(),
                content: format!("{}\n\n## Query:\n{}", context, query),
            },
        ])
    }
    
    fn truncate(&self, text: &str, max_len: usize) -> String {
        if text.len() <= max_len {
            text.to_string()
        } else {
            format!("{}...", &text[..max_len])
        }
    }
}
```

### Tauri Commands

```rust
// src-tauri/src/commands/llm.rs
use tauri::State;
use crate::llm::{LLMClient, ContextBuilder};

#[tauri::command]
pub async fn ask_llm(
    client: State<'_, LLMClient>,
    context_builder: State<'_, ContextBuilder>,
    query: String
) -> Result<String, String> {
    let messages = context_builder.build_context(&query)?;
    client.chat(messages).await
}

#[tauri::command]
pub async fn test_llm_connection(
    base_url: String,
    model: String
) -> Result<bool, String> {
    let client = LLMClient::new(base_url, model);
    let test_messages = vec![
        Message {
            role: "user".to_string(),
            content: "Hello".to_string(),
        }
    ];
    
    match client.chat(test_messages).await {
        Ok(_) => Ok(true),
        Err(e) => Err(format!("Connection failed: {}", e)),
    }
}

#[tauri::command]
pub async fn list_available_models(base_url: String) -> Result<Vec<String>, String> {
    let client = reqwest::Client::new();
    let response = client
        .get(format!("{}/v1/models", base_url))
        .send()
        .await
        .map_err(|e| format!("Failed to fetch models: {}", e))?;
    
    let models: ModelsResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse models: {}", e))?;
    
    Ok(models.data.into_iter().map(|m| m.id).collect())
}
```

## Implementation Steps

### Step 1: LLM Client (6 hours)
1. Add reqwest and tokio dependencies
2. Implement LLMClient struct
3. Add chat and streaming methods
4. Test with LM Studio/Ollama

### Step 2: Context Building (4 hours)
1. Implement ContextBuilder
2. Search relevant notes
3. Include recent tasks
4. Format context for LLM

### Step 3: Integration (4 hours)
1. Create Tauri commands
2. Add configuration UI
3. Test connection
4. Handle errors

### Step 4: Testing (2 hours)
1. Unit tests for client
2. Integration tests
3. Test with different models
4. Document usage

## Troubleshooting

### Connection Refused
```bash
# Ensure LM Studio/Ollama is running
# LM Studio: Start server on port 1234
# Ollama: ollama serve
```

### Model Not Found
```bash
# List available models
curl http://localhost:1234/v1/models

# Download model in LM Studio or:
ollama pull qwen:4b
```

### Slow Responses
```rust
// Reduce max_tokens or use smaller model
let request = ChatRequest {
    max_tokens: 500,  // Reduce from 1000
    // ...
};
```

## Completion Checklist

- [ ] All deliverables checked off
- [ ] All acceptance criteria met
- [ ] LLM client working
- [ ] Context building effective
- [ ] Configuration UI complete
- [ ] Tested with real LLM
- [ ] Ready for AI suggestions (TASK-014)

## Time Tracking

**Estimated**: 16 hours  
**Breakdown**:
- LLM client: 6 hours
- Context building: 4 hours
- Integration: 4 hours
- Testing: 2 hours

**Actual**: [To be filled during implementation]

---

**Task Status**: ⏳ **NOT STARTED**  
**Previous Task**: [011: Audio Capture](task-011-audio-capture.md)  
**Next Task**: [013: Floating HUD](task-013-floating-hud.md)  
**Created**: 2026-01-04  
**Last Updated**: 2026-01-04
