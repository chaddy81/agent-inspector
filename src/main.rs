use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod models;
mod parser;
mod storage;
mod search;
mod timeline;
mod analytics;
mod replay;
mod costs;
mod export;
mod batch;
mod license;
mod tui;
mod simple_browser;

use storage::Storage;
#[derive(Parser)]
#[command(name = "agent-inspector")]
#[command(about = "Analyze and debug AI agent sessions")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a directory for agent session logs
    Scan {
        /// Directory to scan for session logs
        path: PathBuf,
    },
    /// List all stored sessions
    List,
    /// Interactive session inspector
    Inspect,
    /// Interactive session browser (TUI)
    Browse,
    /// Search across session messages
    Search {
        /// Search query
        query: String,
        /// Filter by agent type
        #[arg(long)]
        agent: Option<String>,
        /// Filter by date range (start)
        #[arg(long)]
        after: Option<String>,
        /// Filter by date range (end)
        #[arg(long)]
        before: Option<String>,
    },
    /// Show detailed session timeline
    Show {
        /// Session ID to display
        session_id: String,
    },
    /// View session timeline with ASCII art
    Timeline {
        /// Session ID to display
        session_id: String,
    },
    /// View aggregate statistics
    Stats,
    /// Replay session step-by-step (premium)
    Replay {
        /// Session ID to replay
        session_id: String,
        /// Playback speed multiplier
        #[arg(long, default_value = "1.0")]
        speed: f64,
    },
    /// Analyze costs (premium)
    Costs {
        /// Group by: agent, day, week, month, tool
        #[arg(long, default_value = "agent")]
        group_by: String,
        /// Export to file (csv or json)
        #[arg(long)]
        export: Option<String>,
    },
    /// Export session data (premium)
    Export {
        /// Session ID to export
        session_id: String,
        /// Export format: markdown, json, html
        #[arg(long, default_value = "markdown")]
        format: String,
        /// Output file (defaults to stdout)
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Batch analysis across multiple sessions (premium)
    Analyze {
        /// Directory to analyze
        #[arg(long)]
        directory: PathBuf,
        /// Generate recommendations
        #[arg(long)]
        recommendations: bool,
    },
    /// Activate premium license
    Activate {
        /// License key
        key: String,
    },
    /// Show license status
    License,
    /// List all projects with session counts
    Projects,
    /// Interactively select and view sessions
    Select,
    /// Scan only a specific project
    ScanProject {
        /// Project name or path
        project: String,
    },
    /// Generate a test license key (for development only)
    #[command(hide = true)]
    GenerateLicense,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let db_path = dirs::home_dir()
        .ok_or("Could not find home directory")?
        .join(".agent-inspector")
        .join("sessions.db");

    // Ensure directory exists
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut storage = Storage::new(&db_path)?;

    match cli.command {
        Commands::Scan { path } => {
            println!("Scanning directory: {:?}", path);
            let sessions = parser::scan_directory(&path)?;
            println!("Found {} sessions", sessions.len());

            for session in &sessions {
                storage.store_session(session)?;
                println!("Stored session: {}", session.id);
            }

            println!("Scan complete. {} sessions stored.", sessions.len());
        }
        Commands::List => {
            let sessions = storage.list_sessions()?;
            if sessions.is_empty() {
                println!("No sessions found. Run 'agent-inspector scan <path>' first.");
                return Ok(());
            }

            println!("{:<40} {:<15} {:<20} {:<10}", "SESSION ID", "AGENT TYPE", "STARTED", "MESSAGES");
            println!("{}", "-".repeat(85));

            for session in sessions {
                let started = chrono::DateTime::from_timestamp(session.started_at, 0)
                    .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_else(|| "unknown".to_string());

                println!(
                    "{:<40} {:<15} {:<20} {:<10}",
                    session.id,
                    session.agent_type,
                    started,
                    session.message_count
                );
            }
        }
        Commands::Inspect => {
            let sessions = storage.list_sessions()?;
            
            if sessions.is_empty() {
                println!("No sessions found. Run 'agent-inspector scan <path>' first.");
                return Ok(());
            }
            
            // Sort by date (most recent first)
            let mut sorted_sessions = sessions;
            sorted_sessions.sort_by(|a, b| b.started_at.cmp(&a.started_at));
            
            let mut browser = simple_browser::SimpleBrowser::new(sorted_sessions);
            browser.run(&storage)?;
        }
        Commands::Browse => {
            let sessions = storage.list_sessions()?;
            
            if sessions.is_empty() {
                println!("No sessions found. Run 'agent-inspector scan <path>' first.");
                return Ok(());
            }
            
            // Sort by date (most recent first)
            let mut sorted_sessions = sessions;
            sorted_sessions.sort_by(|a, b| b.started_at.cmp(&a.started_at));
            
            let mut browser = tui::SessionBrowser::new(sorted_sessions);
            browser.run(&storage)?;
        }
        Commands::Search { query, agent, after: _, before: _ } => {
            println!("Searching for: {}", query);
            let results = storage.search_messages(&query, agent.as_deref())?;

            if results.is_empty() {
                println!("No results found.");
                return Ok(());
            }

            println!("Found {} results:", results.len());
            for result in results {
                let timestamp = chrono::DateTime::from_timestamp(result.timestamp, 0)
                    .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                    .unwrap_or_else(|| "unknown".to_string());

                println!("\n[{}] {} ({})", timestamp, result.session_id, result.agent_type);
                println!("  {}", result.content.chars().take(200).collect::<String>());
            }
        }
        Commands::Show { session_id } => {
            match storage.get_session(&session_id)? {
                Some(session) => {
                    println!("Session: {} ({})", session.id, session.agent_type);
                    println!("Source: {}", session.source);
                    println!("Messages: {}", session.message_count);
                    println!();

                    for message in &session.messages {
                        let timestamp = chrono::DateTime::from_timestamp(message.timestamp, 0)
                            .map(|dt| dt.format("%H:%M:%S").to_string())
                            .unwrap_or_else(|| "??:??:??".to_string());

                        println!("[{}] [{}]", timestamp, message.role.as_str());

                        if let Some(tool_name) = &message.tool_name {
                            println!("  Tool: {}", tool_name);
                        }

                        let content_preview = if message.content.len() > 200 {
                            format!("{}...", &message.content.chars().take(200).collect::<String>())
                        } else {
                            message.content.clone()
                        };

                        println!("  {}", content_preview);
                        println!();
                    }
                }
                None => {
                    eprintln!("Session not found: {}", session_id);
                    std::process::exit(1);
                }
            }
        }
        Commands::Timeline { session_id } => {
            match storage.get_session(&session_id)? {
                Some(session) => {
                    println!("{}", timeline::render_timeline(&session));
                }
                None => {
                    eprintln!("Session not found: {}", session_id);
                    std::process::exit(1);
                }
            }
        }
        Commands::Stats => {
            let stats = storage.get_stats()?;

            println!("Total sessions: {}", stats.session_count);
            println!("Total cost: ${:.2}", stats.total_cost);

            if let (Some(min), Some(max)) = (stats.min_date, stats.max_date) {
                let min_date = chrono::DateTime::from_timestamp(min, 0)
                    .map(|dt| dt.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                let max_date = chrono::DateTime::from_timestamp(max, 0)
                    .map(|dt| dt.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                println!("Date range: {} to {}", min_date, max_date);
            }

            if !stats.agent_stats.is_empty() {
                println!("\nBy agent type:");
                for agent_stat in &stats.agent_stats {
                    println!(
                        "  {}: {} sessions (${:.2})",
                        agent_stat.agent_type, agent_stat.session_count, agent_stat.total_cost
                    );
                }
            }
        }
        Commands::Replay { session_id, speed } => {
            println!("Replaying session: {} at {}x speed", session_id, speed);
            // TODO: Implement replay
        }
        Commands::Costs { group_by, export: _ } => {
            println!("Analyzing costs by: {}", group_by);
            // TODO: Implement costs
        }
        Commands::Export { session_id, format, output } => {
            match storage.get_session(&session_id)? {
                Some(session) => {
                    let content = match format.as_str() {
                        "markdown" | "md" => export::export_markdown(&session),
                        "json" => export::export_json(&session),
                        "html" => export::export_html(&session),
                        _ => {
                            eprintln!("Unknown format: {}", format);
                            std::process::exit(1);
                        }
                    };

                    if let Some(output_path) = output {
                        std::fs::write(&output_path, content)?;
                        println!("Exported to: {:?}", output_path);
                    } else {
                        println!("{}", content);
                    }
                }
                None => {
                    eprintln!("Session not found: {}", session_id);
                    std::process::exit(1);
                }
            }
        }
        Commands::Analyze { directory, recommendations: _ } => {
            println!("Analyzing directory: {:?}", directory);
            // TODO: Implement analyze
        }
        Commands::Activate { key } => {
            let license = license::License::validate(&key);
            if license.valid {
                let license_path = dirs::home_dir()
                    .ok_or("Could not find home directory")?
                    .join(".agent-inspector")
                    .join("license.key");
                license.save(&license_path)?;
                println!("License activated successfully!");
            } else {
                eprintln!("License activation failed: {}", license.message);
                std::process::exit(1);
            }
        }
        Commands::License => {
            let license_path = dirs::home_dir()
                .ok_or("Could not find home directory")?
                .join(".agent-inspector")
                .join("license.key");

            match license::License::load(&license_path) {
                Some(license) if license.valid => {
                    println!("Status: PREMIUM (licensed)");
                    println!("Key: {}...", &license.key.chars().take(20).collect::<String>());
                }
                Some(license) => {
                    println!("Status: FREE (invalid license)");
                    println!("Message: {}", license.message);
                }
                None => {
                    println!("Status: FREE (no license)");
                    println!("Run 'agent-inspector activate <key>' to unlock premium features.");
                }
            }
        }
        Commands::Projects => {
            let sessions = storage.list_sessions()?;
            
            // Group by project (extract from source path)
            let mut project_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
            for session in &sessions {
                // Extract project name from path like ~/.claude/projects/-Users-chadbartels-Development-gantry/
                if let Some(project) = session.source.split("/.claude/projects/")
                    .nth(1)
                    .and_then(|s| s.split('/').next()) 
                {
                    // Clean up the project name for display
                    let clean_name = clean_project_name(project);
                    *project_counts.entry(clean_name).or_insert(0) += 1;
                }
            }
            
            if project_counts.is_empty() {
                println!("No projects found. Run 'agent-inspector scan <path>' first.");
                return Ok(());
            }
            
            println!("\n╔═══════════════════════════════════════════════════════════════════╗");
            println!("║                         PROJECT SUMMARY                           ║");
            println!("╚═══════════════════════════════════════════════════════════════════╝\n");
            
            let mut projects: Vec<_> = project_counts.into_iter().collect();
            projects.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by count descending
            
            // Show top 15 projects
            for (project, count) in projects.iter().take(15) {
                let bar_length = (*count as f64 / projects[0].1 as f64 * 30.0) as usize;
                let bar = "█".repeat(bar_length);
                println!("  {:<40} {:>3} sessions  {}", project, count, bar);
            }
            
            if projects.len() > 15 {
                println!("\n  ... and {} more projects", projects.len() - 15);
            }
            
            println!("\n───────────────────────────────────────────────────────────────────");
            println!("  Total: {} projects, {} sessions", projects.len(), sessions.len());
            println!("───────────────────────────────────────────────────────────────────\n");
        }
        Commands::Select => {
            use console::Term;
            
            let term = Term::stdout();
            let sessions = storage.list_sessions()?;
            
            if sessions.is_empty() {
                println!("No sessions found. Run 'agent-inspector scan <path>' first.");
                return Ok(());
            }
            
            // Sort by date (most recent first)
            let mut sorted_sessions = sessions;
            sorted_sessions.sort_by(|a, b| b.started_at.cmp(&a.started_at));
            
            println!("\n=== SESSION SELECTOR ===\n");
            println!("Found {} sessions. Showing most recent 20:\n", sorted_sessions.len());
            
            for (idx, session) in sorted_sessions.iter().take(20).enumerate() {
                let started = chrono::DateTime::from_timestamp(session.started_at, 0)
                    .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                
                println!("{:2}. {} | {} | {} msgs | {}", 
                    idx + 1,
                    session.id,
                    session.agent_type,
                    session.message_count,
                    started
                );
            }
            
            println!("\nEnter session number (1-20) or 'q' to quit: ");
            
            match term.read_key() {
                Ok(key) => {
                    let input = format!("{:?}", key);
                    // Extract the character from debug format like Char('1') -> 1
                    let input = if input.starts_with("Char('") && input.ends_with("')") {
                        input[6..input.len()-2].to_string()
                    } else {
                        input
                    };
                    
                    if input == "q" {
                        println!("Cancelled.");
                        return Ok(());
                    }
                    
                    if let Ok(num) = input.parse::<usize>() {
                        if num >= 1 && num <= 20 && num <= sorted_sessions.len() {
                            let session_id = &sorted_sessions[num - 1].id;
                            println!("\nSelected session: {}\n", session_id);
                            
                            // Show the session
                            if let Some(session) = storage.get_session(session_id)? {
                                println!("{}", timeline::render_timeline(&session));
                            }
                        } else {
                            println!("Invalid selection.");
                        }
                    } else {
                        println!("Invalid input.");
                    }
                }
                Err(_) => {
                    println!("Error reading input.");
                }
            }
        }
        Commands::ScanProject { project } => {
            // Find the project directory
            let claude_projects_dir = dirs::home_dir()
                .ok_or("Could not find home directory")?
                .join(".claude")
                .join("projects");
            
            // Try to find matching project directory
            let mut project_path = None;
            if let Ok(entries) = std::fs::read_dir(&claude_projects_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_dir() {
                        let dir_name = path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("");
                        
                        // Match by substring
                        if dir_name.contains(&project) {
                            project_path = Some(path);
                            break;
                        }
                    }
                }
            }
            
            let project_path = match project_path {
                Some(p) => p,
                None => {
                    eprintln!("Project not found: {}", project);
                    eprintln!("Available projects:");
                    if let Ok(entries) = std::fs::read_dir(&claude_projects_dir) {
                        for entry in entries.filter_map(|e| e.ok()).take(10) {
                            if entry.path().is_dir() {
                                if let Some(name) = entry.path().file_name().and_then(|n| n.to_str()) {
                                    eprintln!("  - {}", name);
                                }
                            }
                        }
                    }
                    std::process::exit(1);
                }
            };
            
            println!("Scanning project: {:?}\n", project_path);
            let sessions = parser::scan_directory(&project_path)?;
            println!("Found {} sessions\n", sessions.len());
            
            for session in &sessions {
                storage.store_session(session)?;
                println!("✓ Stored: {} ({} messages)", session.id, session.message_count);
            }
            
            println!("\nScan complete. {} sessions stored.", sessions.len());
        }
        Commands::GenerateLicense => {
            let key = license::generate_license();
            println!("{}", key);
        }
    }

    Ok(())
}
/// Clean up project name for display
fn clean_project_name(raw_name: &str) -> String {
    // Remove leading hyphens and convert remaining hyphens to spaces for readability
    // Example: "-Users-chadbartels-Development-gantry" -> "Users chadbartels Development gantry"
    let cleaned = raw_name.trim_start_matches('-');
    cleaned.replace('-', " ")
}