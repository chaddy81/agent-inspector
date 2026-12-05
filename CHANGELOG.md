# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-05

### Added

- Initial release
- Session log parsing for Claude Code, gantry, and generic JSONL formats
- SQLite storage with FTS5 full-text search
- Commands: `scan`, `list`, `search`, `show`, `timeline`, `stats`
- Premium features: license management, export to Markdown/JSON/HTML
- Offline license validation with HMAC-SHA256 signatures
- Release binary build (3.1MB on macOS arm64)

### Features

- **Free Tier**:
  - Scan directories for session logs
  - List all stored sessions
  - Full-text search across messages
  - View session details and timelines
  - Aggregate statistics by agent type

- **Premium Tier**:
  - Export sessions to Markdown, JSON, or HTML
  - License activation and status checking
  - (Future: cost analysis, batch processing, session replay)

### Technical

- Rust implementation with minimal dependencies
- SQLite database at `~/.agent-inspector/sessions.db`
- License stored at `~/.agent-inspector/license.key`
- Support for macOS and Linux

---

## Future Releases

### [0.2.0] - Planned

- Cost analysis with grouping by agent, day, week, month
- Batch analysis across multiple sessions
- Session replay with adjustable speed
- Enhanced export options with charts

### [0.3.0] - Planned

- Web UI for visualization
- Team collaboration features
- API for programmatic access
- Plugin system for custom log formats