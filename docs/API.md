# Location: arpadata/docs/API.md

# ArpaData API Documentation

## Base URL
```
http://localhost:5001
```

## Authentication
Currently no authentication required (local development).

## Endpoints

### Health Check

**GET** `/health`

Check if the service is running.

**Response:**
```json
{
  "status": "healthy",
  "service": "arpadata"
}
```

---

### Generate Code

**POST** `/generate`

Create a new code generation job.

**Request Body:**
```json
{
  "language": "python",
  "codeType": "function",
  "minLines": 50,
  "maxLines": 150,
  "variations": 3,
  "complexity": "intermediate",
  "topic": "sorting algorithms",
  "qualityThreshold": 0.7
}
```

**Parameters:**
- `language`: `python` | `javascript` | `java` | `cpp` | `csharp` | `go` | `rust`
- `codeType`: `function` | `class` | `algorithm` | `api` | `test`
- `minLines`: Minimum lines of code (1-1000)
- `maxLines`: Maximum lines of code (1-1000)
- `variations`: Number of variations (1-10)
- `complexity`: `beginner` | `intermediate` | `advanced` | `expert`
- `topic`: Description of what to generate
- `qualityThreshold`: Quality threshold (0.0-1.0, default 0.7)

**Response:**
```json
{
  "success": true,
  "job_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

---

### Get Job Status

**GET** `/generate/status/{job_id}`

Get the status and results of a generation job.

**Response:**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "config": { ... },
  "status": "completed",
  "progress": 100,
  "message": "Generated 3/3 valid variations",
  "results": [
    {
      "content": "def bubble_sort(arr): ...",
      "lines": 87,
      "tokens": 412,
      "quality": 0.89,
      "variation": 1,
      "validation": {
        "syntax_valid": true,
        "runs_without_error": true,
        "has_output": true,
        "quality_score": 0.85,
        "errors": []
      }
    }
  ],
  "stats": {
    "total_lines": 261,
    "total_tokens": 1236,
    "avg_quality": 0.87,
    "estimated_price": 0.015,
    "syntax_errors": 0,
    "runtime_errors": 0,
    "success_rate": 100.0
  },
  "created_at": "2025-12-08T12:00:00Z",
  "completed_at": "2025-12-08T12:05:00Z"
}
```

**Status values:**
- `pending`: Job created, waiting to start
- `running`: Code generation in progress
- `completed`: Job finished successfully
- `failed`: Job failed with errors

---

### Download Package

**GET** `/generate/download/{job_id}`

Download a ZIP package containing all generated code.

**Response:**
- Content-Type: `application/zip`
- Contains:
  - `variation_1.py`, `variation_2.py`, etc.
  - `metadata.json` - Job configuration and statistics
  - `README.md` - Human-readable report

---

### LM Studio Status

**GET** `/lm_studio/status`

Check if LM Studio is connected and get loaded models.

**Response:**
```json
{
  "running": true,
  "models": [
    "deepseek-coder-1.3b-instruct"
  ]
}
```

---

### Chat

**POST** `/chat`

Send a message to the loaded model.

**Request Body:**
```json
{
  "message": "Write a Python function to reverse a string"
}
```

**Response:**
```json
{
  "response": "Here's a Python function to reverse a string: ..."
}
```

---

### Clear Chat

**POST** `/clear`

Clear chat history.

**Response:**
```json
{
  "success": true
}
```

---

### Model Info

**GET** `/info`

Get information about the loaded model.

**Response:**
```json
{
  "loaded": true,
  "models": ["deepseek-coder-1.3b-instruct"],
  "server": "LM Studio"
}
```

---

## Error Responses

All endpoints may return error responses:

```json
{
  "error": "Error message",
  "success": false
}
```

**HTTP Status Codes:**
- `200 OK` - Success
- `400 Bad Request` - Invalid input
- `404 Not Found` - Resource not found
- `500 Internal Server Error` - Server error
- `503 Service Unavailable` - LM Studio not running

---

## Rate Limiting

Currently no rate limiting (local development).

## Examples

### cURL Examples

```bash
# Generate code
curl -X POST http://localhost:5001/generate \
  -H "Content-Type: application/json" \
  -d '{
    "language": "python",
    "codeType": "function",
    "minLines": 50,
    "maxLines": 150,
    "variations": 3,
    "complexity": "intermediate",
    "topic": "binary search tree"
  }'

# Check status
curl http://localhost:5001/generate/status/550e8400-e29b-41d4-a716-446655440000

# Download results
curl http://localhost:5001/generate/download/550e8400-e29b-41d4-a716-446655440000 \
  -o results.zip

# Check LM Studio
curl http://localhost:5001/lm_studio/status

# Chat
curl -X POST http://localhost:5001/chat \
  -H "Content-Type: application/json" \
  -d '{"message": "Explain recursion"}'
```

### JavaScript/Fetch Example

```javascript
// Generate code
const response = await fetch('http://localhost:5001/generate', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    language: 'javascript',
    codeType: 'function',
    minLines: 100,
    maxLines: 200,
    variations: 2,
    complexity: 'advanced',
    topic: 'promise chain implementation'
  })
});

const { job_id } = await response.json();

// Poll for results
const checkStatus = async () => {
  const res = await fetch(`http://localhost:5001/generate/status/${job_id}`);
  const job = await res.json();
  
  if (job.status === 'completed') {
    console.log('Results:', job.results);
  } else if (job.status === 'running') {
    setTimeout(checkStatus, 1000);
  }
};

checkStatus();
```
