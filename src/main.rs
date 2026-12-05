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

use models::Session;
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
        Commands::Search { query, agent, after, before } => {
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
        Commands::Costs { group_by, export } => {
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
        Commands::Analyze { directory, recommendations } => {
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
        Commands::GenerateLicense => {
            let key = license::generate_license();
            println!("{}", key);
        }
    }

    Ok(())
}