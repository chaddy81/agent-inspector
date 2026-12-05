# Agent Inspector

Analyze, debug, and audit AI agent sessions from the command line.

## Features

### Free Tier
- **Scan & Parse**: Parse JSONL session logs from Claude Code, gantry, or custom frameworks
- **Search**: Full-text search across all session messages using SQLite FTS5
- **Timeline**: View detailed session timelines with timestamps and tool calls
- **Statistics**: Aggregate stats by agent type, date range, and message counts

### Premium Tier ($49 one-time)
- **Export**: Export sessions to Markdown, JSON, or HTML formats
- **License Management**: Offline license validation with HMAC-signed keys
- **Advanced Analytics**: Cost analysis and batch processing (coming soon)

## Installation

### From Source

```bash
git clone https://github.com/yourusername/agent-inspector
cd agent-inspector
cargo build --release
```

The binary will be at `target/release/agent-inspector`.

### Using Installer Script

```bash
curl -fsSL https://raw.githubusercontent.com/yourusername/agent-inspector/main/install.sh | bash
```

## Usage

### Scan Session Logs

```bash
# Scan Claude Code logs
agent-inspector scan ~/.claude/projects/

# Scan custom directory
agent-inspector scan /path/to/logs
```

### List Sessions

```bash
agent-inspector list
```

### Search Messages

```bash
# Simple search
agent-inspector search "parser implementation"

# Filter by agent type
agent-inspector search "error" --agent claude-code
```

### View Session Details

```bash
# Show session messages
agent-inspector show <session-id>

# View timeline
agent-inspector timeline <session-id>
```

### Statistics

```bash
agent-inspector stats
```

### Premium Features

```bash
# Activate license
agent-inspector activate <license-key>

# Check license status
agent-inspector license

# Export session (requires license)
agent-inspector export <session-id> --format markdown
agent-inspector export <session-id> --format json
agent-inspector export <session-id> --format html
```

## Supported Log Formats

- **Claude Code**: JSONL files in `~/.claude/projects/`
- **Gantry**: Observer logs from `.gantry/` or `$GANTRY_HOME`
- **Generic JSONL**: Any JSONL file with session/message structure

## Architecture

- **Language**: Rust (performance + safety)
- **Storage**: SQLite with FTS5 for fast full-text search
- **Dependencies**: Minimal (clap, serde, rusqlite, chrono, walkdir)

## Development

```bash
# Build
cargo build

# Run tests
cargo test

# Build release
cargo build --release

# Generate test license (development only)
cargo run -- generate-license
```

## License

Proprietary. Free tier available. Premium tier requires purchase.

## Support

For issues and questions, please open an issue on GitHub.