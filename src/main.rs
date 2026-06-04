use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Path to the API key file
    #[arg(short, long, default_value = "api.key")]
    api_key_file: String,

    /// Output in JSON format
    #[arg(short, long, default_value_t = false)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Send a chat completion request
    Chat {
        /// The prompt to send to Agnes 2.0 Flash
        prompt: String,

        /// Temperature for the response
        #[arg(short, long, default_value_t = 0.7)]
        temperature: f32,

        /// Max tokens for the response
        #[arg(short, long, default_value_t = 2048)]
        max_tokens: u32,
    },
    /// Generate an image
    Image {
        /// The prompt for image generation
        prompt: String,

        /// Number of images to generate
        #[arg(short, long, default_value_t = 1)]
        n: u32,

        /// Size of the image (e.g., 1024x1024)
        #[arg(short, long, default_value = "1024x1024")]
        size: String,
    },
    /// Generate a video (Asynchronous)
    Video {
        /// The prompt for video generation
        prompt: String,

        /// Duration of the video in seconds
        #[arg(short, long, default_value_t = 5)]
        duration: u32,

        /// Resolution of the video (e.g., 720p, 1080p)
        #[arg(short, long, default_value = "720p")]
        resolution: String,
    },
    /// Display the changelog
    Changelog,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Deserialize, Serialize, Debug)]
struct ResponseMessage {
    content: String,
}

#[derive(Deserialize, Serialize, Debug)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Serialize)]
struct ImageRequest {
    model: String,
    prompt: String,
    n: u32,
    size: String,
}

#[derive(Deserialize, Serialize, Debug)]
struct ImageResponse {
    data: Vec<ImageData>,
}

#[derive(Deserialize, Serialize, Debug)]
struct ImageData {
    url: String,
}

#[derive(Serialize)]
struct VideoRequest {
    model: String,
    prompt: String,
    duration: u32,
    resolution: String,
}

#[derive(Deserialize, Serialize, Debug)]
struct VideoResponse {
    task_id: String,
    status: String,
}

#[derive(Serialize, Debug)]
struct ChangelogEntry {
    version: String,
    date: String,
    changes: Vec<String>,
}

#[derive(Serialize, Debug)]
struct Changelog {
    entries: Vec<ChangelogEntry>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Read API key from specified file
    let api_key = fs::read_to_string(&cli.api_key_file)
        .map(|s| s.trim().to_string())
        .map_err(|e| format!("Failed to read API key from {}: {}", cli.api_key_file, e))?;

    let client = reqwest::Client::new();

    match cli.command {
        Commands::Chat { prompt, temperature, max_tokens } => {
            let request_body = ChatRequest {
                model: "agnes-2.0-flash".to_string(),
                messages: vec![
                    Message {
                        role: "system".to_string(),
                        content: "You are a helpful assistant.".to_string(),
                    },
                    Message {
                        role: "user".to_string(),
                        content: prompt,
                    },
                ],
                temperature,
                max_tokens,
            };

            let response = client
                .post("https://apihub.agnes-ai.com/v1/chat/completions")
                .header("Authorization", format!("Bearer {}", api_key))
                .json(&request_body)
                .send()
                .await?;

            if !response.status().is_success() {
                let status = response.status();
                let error_text = response.text().await?;
                eprintln!("Error from API (Status {}): {}", status, error_text);
                std::process::exit(1);
            }

            let chat_response: ChatResponse = response.json().await?;

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&chat_response)?);
            } else if let Some(choice) = chat_response.choices.first() {
                println!("{}", choice.message.content);
            } else {
                eprintln!("No response content received.");
            }
        }
        Commands::Image { prompt, n, size } => {
            let request_body = ImageRequest {
                model: "agnes-image-2.1-flash".to_string(),
                prompt,
                n,
                size,
            };

            let response = client
                .post("https://apihub.agnes-ai.com/v1/images/generations")
                .header("Authorization", format!("Bearer {}", api_key))
                .json(&request_body)
                .send()
                .await?;

            if !response.status().is_success() {
                let status = response.status();
                let error_text = response.text().await?;
                eprintln!("Error from API (Status {}): {}", status, error_text);
                std::process::exit(1);
            }

            let image_response: ImageResponse = response.json().await?;

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&image_response)?);
            } else {
                for (i, data) in image_response.data.iter().enumerate() {
                    println!("Image {}: {}", i + 1, data.url);
                }
            }
        }
        Commands::Video { prompt, duration, resolution } => {
            let request_body = VideoRequest {
                model: "agnes-video-v2.0".to_string(),
                prompt,
                duration,
                resolution,
            };

            let response = client
                .post("https://apihub.agnes-ai.com/v1/video/generations")
                .header("Authorization", format!("Bearer {}", api_key))
                .json(&request_body)
                .send()
                .await?;

            if !response.status().is_success() {
                let status = response.status();
                let error_text = response.text().await?;
                eprintln!("Error from API (Status {}): {}", status, error_text);
                std::process::exit(1);
            }

            let video_response: VideoResponse = response.json().await?;

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&video_response)?);
            } else {
                println!("Video generation task started!");
                println!("Task ID: {}", video_response.task_id);
                println!("Status: {}", video_response.status);
                println!("Please check back later for the result.");
            }
        }
        Commands::Changelog => {
            let changelog_content = fs::read_to_string("CHANGELOG.md")
                .map_err(|e| format!("Failed to read CHANGELOG.md: {}", e))?;

            let mut entries: Vec<ChangelogEntry> = Vec::new();
            let mut current_version: Option<String> = None;
            let mut current_date: Option<String> = None;
            let mut current_changes: Vec<String> = Vec::new();

            for line in changelog_content.lines() {
                if line.starts_with("## [") && line.contains("] - ") {
                    // New version entry
                    if let (Some(version), Some(date)) = (current_version.take(), current_date.take()) {
                        entries.push(ChangelogEntry {
                            version,
                            date,
                            changes: current_changes.drain(..).collect(),
                        });
                    }

                    let parts: Vec<&str> = line.split("] - ").collect();
                    if parts.len() == 2 {
                        let version_str = parts[0].trim_start_matches("## [").to_string();
                        let date_str = parts[1].trim().to_string();
                        current_version = Some(version_str);
                        current_date = Some(date_str);
                    }
                } else if line.starts_with("- ") && current_version.is_some() {
                    // Change item for the current version
                    current_changes.push(line.trim_start_matches("- ").to_string());
                }
            }

            // Push the last entry
            if let (Some(version), Some(date)) = (current_version.take(), current_date.take()) {
                entries.push(ChangelogEntry {
                    version,
                    date,
                    changes: current_changes.drain(..).collect(),
                });
            }

            let changelog = Changelog { entries };

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&changelog)?);
            } else {
                // For non-JSON output, print a simple representation
                for entry in changelog.entries {
                    println!("Version: {} ({})", entry.version, entry.date);
                    for change in entry.changes {
                        println!("  - {}", change);
                    }
                    println!();
                }
            }
        }
    }

    Ok(())
}
