CREATE TABLE IF NOT EXISTS strings (
  value TEXT PRIMARY KEY,
  id TEXT NOT NULL,                  -- sha256 hex
  created_at TEXT NOT NULL,          -- ISO-8601 UTC
  length INTEGER NOT NULL,
  is_palindrome INTEGER NOT NULL,    -- 0/1
  unique_characters INTEGER NOT NULL,
  word_count INTEGER NOT NULL,
  sha256_hash TEXT NOT NULL,
  character_frequency_map TEXT NOT NULL -- JSON
);

CREATE INDEX IF NOT EXISTS idx_len ON strings(length);
CREATE INDEX IF NOT EXISTS idx_wc ON strings(word_count);
CREATE INDEX IF NOT EXISTS idx_pal ON strings(is_palindrome);
