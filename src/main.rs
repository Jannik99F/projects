mod database;
mod dice;
mod stats;
mod weighted_random;

use anyhow::Result;
use clap::{Parser, Subcommand};
use database::RollDatabase;
use dice::{RollType, WeightedCoin, WeightedDice};
use stats::calculate_statistics;

#[derive(Parser)]
#[command(name = "weighted-dice-simulator")]
#[command(about = "A weighted dice and coin simulator with database storage", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Database URL (local file path or Turso URL)
    #[arg(long, default_value = "rolls.db")]
    db_url: String,

    /// Authentication token for Turso database
    #[arg(long)]
    auth_token: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Flip a coin
    Coin {
        /// Weight for heads (default: 1.0)
        #[arg(long, default_value = "1.0")]
        heads_weight: f64,

        /// Weight for tails (default: 1.0)
        #[arg(long, default_value = "1.0")]
        tails_weight: f64,

        /// Number of times to flip the coin
        #[arg(short, long, default_value = "1")]
        count: u32,
    },

    /// Roll a dice
    Dice {
        /// Number of sides on the dice
        #[arg(short, long, default_value = "6")]
        sides: u32,

        /// Weights for each side (comma-separated, e.g., "1.0,2.0,1.0,1.0,1.0,1.0")
        #[arg(short, long)]
        weights: Option<String>,

        /// Number of times to roll the dice
        #[arg(short, long, default_value = "1")]
        count: u32,
    },

    /// Show statistics for all stored rolls
    Stats {
        /// Filter by type: "all", "dice", or "coin"
        #[arg(short, long, default_value = "all")]
        filter: String,
    },

    /// List recent rolls
    List {
        /// Number of recent rolls to display
        #[arg(short, long, default_value = "10")]
        limit: u32,
    },

    /// Clear all stored rolls
    Clear,

    /// Show total count of rolls
    Count,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Get auth token from CLI or environment variable
    let auth_token = cli.auth_token
        .or_else(|| std::env::var("TURSO_AUTH_TOKEN").ok());

    // Initialize database
    let db = RollDatabase::new(
        &cli.db_url,
        auth_token.as_deref(),
    )
    .await?;

    match cli.command {
        Commands::Coin {
            heads_weight,
            tails_weight,
            count,
        } => {
            let coin = WeightedCoin::with_weights(heads_weight, tails_weight);
            println!("Flipping coin {} time(s)...", count);
            println!(
                "Weights - Heads: {}, Tails: {}",
                heads_weight, tails_weight
            );

            let mut results = Vec::new();
            for i in 0..count {
                let roll_result = coin.flip_result()?;
                let outcome = if roll_result.result == 1 {
                    "Heads"
                } else {
                    "Tails"
                };
                println!("Flip {}: {}", i + 1, outcome);
                results.push(roll_result);
            }

            // Save to database
            db.save_rolls(&results).await?;
            println!("\nResults saved to database!");
        }

        Commands::Dice {
            sides,
            weights,
            count,
        } => {
            let dice = if let Some(weights_str) = weights {
                let weight_vec: Result<Vec<f64>, _> = weights_str
                    .split(',')
                    .map(|s| s.trim().parse::<f64>())
                    .collect();

                match weight_vec {
                    Ok(w) => {
                        println!("Using custom weights: {:?}", w);
                        WeightedDice::with_weights(sides, w)?
                    }
                    Err(_) => {
                        eprintln!("Invalid weights format. Using fair dice.");
                        WeightedDice::new(sides)
                    }
                }
            } else {
                WeightedDice::new(sides)
            };

            println!("Rolling {}-sided dice {} time(s)...", sides, count);

            let results = dice.roll_multiple_results(count)?;
            for (i, roll) in results.iter().enumerate() {
                println!("Roll {}: {}", i + 1, roll.result);
            }

            // Save to database
            db.save_rolls(&results).await?;
            println!("\nResults saved to database!");
        }

        Commands::Stats { filter } => {
            let rolls = match filter.as_str() {
                "dice" => db.get_dice_rolls().await?,
                "coin" => db.get_coin_flips().await?,
                _ => db.get_all_rolls().await?,
            };

            if rolls.is_empty() {
                println!("No rolls found in database.");
                return Ok(());
            }

            let results: Vec<u32> = rolls.iter().map(|r| r.result).collect();

            println!("Statistics for {} rolls:", rolls.len());
            println!("Filter: {}\n", filter);

            if let Some(stats) = calculate_statistics(&results) {
                println!("{}", stats.format());
            }

            // Show distribution for coin flips
            if filter == "coin" || filter == "all" {
                let coin_results: Vec<u32> = rolls
                    .iter()
                    .filter(|r| matches!(r.roll_type, RollType::Coin))
                    .map(|r| r.result)
                    .collect();

                if !coin_results.is_empty() {
                    let heads = coin_results.iter().filter(|&&r| r == 1).count();
                    let tails = coin_results.iter().filter(|&&r| r == 0).count();
                    println!("\nCoin Distribution:");
                    println!("Heads: {} ({:.2}%)", heads, (heads as f64 / coin_results.len() as f64) * 100.0);
                    println!("Tails: {} ({:.2}%)", tails, (tails as f64 / coin_results.len() as f64) * 100.0);
                }
            }
        }

        Commands::List { limit } => {
            let rolls = db.get_recent_rolls(limit).await?;

            if rolls.is_empty() {
                println!("No rolls found in database.");
                return Ok(());
            }

            println!("Recent {} rolls:", rolls.len());
            for (i, roll) in rolls.iter().enumerate() {
                let roll_type_str = match &roll.roll_type {
                    RollType::Coin => "Coin".to_string(),
                    RollType::Dice { sides } => format!("D{}", sides),
                };

                let result_str = if matches!(roll.roll_type, RollType::Coin) {
                    if roll.result == 1 {
                        "Heads".to_string()
                    } else {
                        "Tails".to_string()
                    }
                } else {
                    roll.result.to_string()
                };

                println!("{}. {} -> {}", i + 1, roll_type_str, result_str);
            }
        }

        Commands::Clear => {
            db.clear_all_rolls().await?;
            println!("All rolls cleared from database.");
        }

        Commands::Count => {
            let count = db.get_roll_count().await?;
            println!("Total rolls in database: {}", count);
        }
    }

    Ok(())
}
