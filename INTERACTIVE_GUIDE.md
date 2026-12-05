# Agent Inspector: Interactive Session Selection Guide

**New Feature:** Easy project and session selection  
**Date:** 2026-12-05

---

## Overview

Agent Inspector now includes three new commands to make it easier to find and inspect specific projects and sessions:

1. **`projects`** - List all projects with session counts
2. **`scan-project <name>`** - Scan only a specific project
3. **`select`** - Interactively choose and view sessions

---

## New Commands

### 1. `projects` - View All Projects

See all your Claude Code projects and how many sessions each has:

```bash
agent-inspector projects
```

**Output:**
```
PROJECT                                                  SESSIONS
----------------------------------------------------------------------
-Users-chadbartels-Development-gantry                          45
-Users-chadbartels-Development-vezu-saas_landing               23
-Users-chadbartels-Development-agent-inspector                  18
...

Total projects: 163
Total sessions: 419
```

**Use cases:**
- See which projects you use most
- Find projects with many sessions (may need cleanup)
- Identify rarely-used projects

---

### 2. `scan-project <name>` - Scan Specific Project

Scan only one project instead of all Claude Code logs:

```bash
# Scan by project name (partial match)
agent-inspector scan-project gantry

# Scan with full project path
agent-inspector scan-project -Users-chadbartels-Development-gantry
```

**Output:**
```
Scanning project: "/Users/chadbartels/.claude/projects/-Users-chadbartels-Development-gantry"

Found 45 sessions

✓ Stored: 92f4ff51-4956-4cad-9fa4-3f7a4c603630 (18 messages)
✓ Stored: 5bd7969a-93a9-44d8-a817-6f15a38b97ba (12 messages)
✓ Stored: ad7df373-2ff8-470d-b5fe-9ed9579692ba (8 messages)
...

Scan complete. 45 sessions stored.
```

**Use cases:**
- Quickly scan a specific project
- Avoid scanning entire `~/.claude/projects/` directory
- Focus on one project at a time

**Benefits:**
- Faster than scanning all projects
- Cleaner database (only relevant sessions)
- Easier to find what you're looking for

---

### 3. `select` - Interactive Session Picker

Interactively browse and select sessions to view:

```bash
agent-inspector select
```

**Output:**
```
=== SESSION SELECTOR ===

Found 419 sessions. Showing most recent 20:

 1. 92f4ff51-4956-4cad-9fa4-3f7a4c603630 | last-prompt | 18 msgs | 2026-10-29 19:56
 2. 5bd7969a-93a9-44d8-a817-6f15a38b97ba | user | 12 msgs | 2026-12-02 17:40
 3. ad7df373-2ff8-470d-b5fe-9ed9579692ba | queue-operation | 8 msgs | 2026-12-01 19:43
...

Enter session number (1-20) or 'q' to quit:
```

Type a number (1-20) to view that session's timeline, or 'q' to quit.

**Use cases:**
- Browse recent sessions interactively
- Quick preview without remembering session IDs
- Explore what's in your logs

---

## Workflow Examples

### Example 1: Investigate a Specific Project

```bash
# 1. See all projects
agent-inspector projects

# 2. Scan just the gantry project
agent-inspector scan-project gantry

# 3. List sessions in that project
agent-inspector list

# 4. View a specific session
agent-inspector show <session-id>
```

### Example 2: Find Recent Work

```bash
# 1. Use interactive selector
agent-inspector select

# 2. Pick a session number from the list
# 3. View its timeline automatically
```

### Example 3: Clean Database and Rescan

```bash
# 1. Clear old data
rm -rf ~/.agent-inspector

# 2. Scan only relevant projects
agent-inspector scan-project gantry
agent-inspector scan-project vezu-saas

# 3. View projects
agent-inspector projects
```

### Example 4: Debug a Failing Session

```bash
# 1. Search for errors
agent-inspector search "500 - Internal Server Error"

# 2. Note the session ID from results

# 3. View full conversation
agent-inspector show <session-id>

# 4. Export for team review
agent-inspector export <session-id> --format markdown > bug-report.md
```

---

## Comparison: Old vs New Workflow

### Old Way (Before)
```bash
# Scan everything (slow, lots of irrelevant data)
agent-inspector scan ~/.claude/projects/

# List all sessions (overwhelming)
agent-inspector list

# Manually search for session ID
agent-inspector search "some keyword"

# View session
agent-inspector show <session-id>
```

**Problems:**
- Scans 1,243 files every time
- Lists 419 sessions (hard to navigate)
- No way to focus on specific projects
- Must remember or search for session IDs

### New Way (After)
```bash
# See what projects exist
agent-inspector projects

# Scan only what you need
agent-inspector scan-project gantry

# Interactively pick sessions
agent-inspector select

# View selected session
# (automatically shown)
```

**Benefits:**
- Fast, targeted scans
- Interactive session selection
- Project-focused workflow
- No need to remember session IDs

---

## Command Reference

| Command | Purpose | Example |
|---------|---------|---------|
| `projects` | List all projects with counts | `agent-inspector projects` |
| `scan-project <name>` | Scan specific project | `agent-inspector scan-project gantry` |
| `select` | Interactive session picker | `agent-inspector select` |
| `scan <path>` | Scan arbitrary directory | `agent-inspector scan ~/.claude/projects/` |
| `list` | List all stored sessions | `agent-inspector list` |
| `show <id>` | View session details | `agent-inspector show 92f4ff51...` |
| `timeline <id>` | View ASCII timeline | `agent-inspector timeline 92f4ff51...` |
| `search <query>` | Search messages | `agent-inspector search "error"` |
| `export <id>` | Export session | `agent-inspector export 92f4ff51... --format markdown` |

---

## Tips & Tricks

### 1. Start with `projects`
Always run `projects` first to see what you have:
```bash
agent-inspector projects
```

### 2. Use Partial Project Names
You don't need the full project path:
```bash
# These all work:
agent-inspector scan-project gantry
agent-inspector scan-project vezu
agent-inspector scan-project agent
```

### 3. Combine Commands
```bash
# Scan multiple projects
agent-inspector scan-project gantry
agent-inspector scan-project vezu-saas

# Then use interactive selector
agent-inspector select
```

### 4. Export for Sharing
```bash
# Find session interactively
agent-inspector select

# Export the one you want
agent-inspector export <session-id> --format html > report.html
```

### 5. Clean Start
```bash
# Remove old database
rm -rf ~/.agent-inspector

# Scan only relevant projects
agent-inspector scan-project my-project

# Fresh, focused database
agent-inspector projects
```

---

## Real-World Example

**Scenario:** You want to review all your work on the gantry project from last week.

```bash
# 1. See what projects exist
$ agent-inspector projects
PROJECT                                                  SESSIONS
----------------------------------------------------------------------
-Users-chadbartels-Development-gantry                          45
...

# 2. Scan just gantry
$ agent-inspector scan-project gantry
Scanning project: "/Users/chadbartels/.claude/projects/-Users-chadbartels-Development-gantry"
Found 45 sessions
✓ Stored: 92f4ff51-4956-4cad-9fa4-3f7a4c603630 (18 messages)
...

# 3. Interactively pick sessions
$ agent-inspector select
=== SESSION SELECTOR ===
Found 45 sessions. Showing most recent 20:

 1. 92f4ff51-4956-4cad-9fa4-3f7a4c603630 | last-prompt | 18 msgs | 2026-10-29 19:56
 2. ...

Enter session number (1-20) or 'q' to quit: 1

# 4. Session timeline is displayed automatically
Session: 92f4ff51-4956-4cad-9fa4-3f7a4c603630 (last-prompt)
...

# 5. Export for your team
$ agent-inspector export 92f4ff51-4956-4cad-9fa4-3f7a4c603630 --format markdown > gantry-session.md
```

---

## Next Steps

### Try It Now
```bash
cd ~/Development/agent-inspector
cargo build --release

# See your projects
./target/release/agent-inspector projects

# Scan a specific project
./target/release/agent-inspector scan-project gantry

# Interactively select sessions
./target/release/agent-inspector select
```

### Improve Your Workflow
1. Start with `projects` to understand your landscape
2. Use `scan-project` to focus on relevant work
3. Use `select` for quick browsing
4. Export findings for sharing

**Agent Inspector now makes it easy to find and inspect exactly what you need!** 🎉