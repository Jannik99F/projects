use crate::dice::{RollResult, RollType};
use anyhow::{Context, Result};
use libsql::{Builder, Connection, Database};

pub struct RollDatabase {
    db: Database,
    conn: Connection,
}

impl RollDatabase {
    /// Creates a new database connection
    ///
    /// # Arguments
    /// * `db_url` - The database URL (can be a local file path or Turso URL)
    /// * `auth_token` - Optional authentication token for Turso
    pub async fn new(db_url: &str, auth_token: Option<&str>) -> Result<Self> {
        let db = if let Some(token) = auth_token {
            Builder::new_remote(db_url.to_string(), token.to_string())
                .build()
                .await
                .context("Failed to connect to remote database")?
        } else {
            Builder::new_local(db_url)
                .build()
                .await
                .context("Failed to create local database")?
        };

        let conn = db
            .connect()
            .context("Failed to establish database connection")?;

        let mut db_instance = Self { db, conn };
        db_instance.initialize().await?;

        Ok(db_instance)
    }

    /// Initializes the database schema
    async fn initialize(&mut self) -> Result<()> {
        self.conn
            .execute(
                "CREATE TABLE IF NOT EXISTS rolls (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    roll_type TEXT NOT NULL,
                    sides INTEGER,
                    result INTEGER NOT NULL,
                    timestamp INTEGER NOT NULL
                )",
                (),
            )
            .await
            .context("Failed to create rolls table")?;

        Ok(())
    }

    /// Saves a roll result to the database
    pub async fn save_roll(&self, roll: &RollResult) -> Result<()> {
        let (roll_type_str, sides) = match &roll.roll_type {
            RollType::Coin => ("coin".to_string(), None),
            RollType::Dice { sides } => ("dice".to_string(), Some(*sides as i64)),
        };

        self.conn
            .execute(
                "INSERT INTO rolls (roll_type, sides, result, timestamp) VALUES (?1, ?2, ?3, ?4)",
                libsql::params![roll_type_str, sides, roll.result as i64, roll.timestamp],
            )
            .await
            .context("Failed to insert roll into database")?;

        Ok(())
    }

    /// Saves multiple roll results to the database
    pub async fn save_rolls(&self, rolls: &[RollResult]) -> Result<()> {
        for roll in rolls {
            self.save_roll(roll).await?;
        }
        Ok(())
    }

    /// Retrieves all rolls from the database
    pub async fn get_all_rolls(&self) -> Result<Vec<RollResult>> {
        let mut stmt = self
            .conn
            .prepare("SELECT roll_type, sides, result, timestamp FROM rolls ORDER BY timestamp DESC")
            .await
            .context("Failed to prepare query")?;

        let mut rows = stmt.query(()).await.context("Failed to execute query")?;

        let mut results = Vec::new();

        while let Some(row) = rows.next().await? {
            let roll_type_str: String = row.get(0)?;
            let sides: Option<i64> = row.get(1)?;
            let result: i64 = row.get(2)?;
            let timestamp: i64 = row.get(3)?;

            let roll_type = match roll_type_str.as_str() {
                "coin" => RollType::Coin,
                "dice" => RollType::Dice {
                    sides: sides.unwrap_or(6) as u32,
                },
                _ => RollType::Dice { sides: 6 },
            };

            results.push(RollResult {
                roll_type,
                result: result as u32,
                timestamp,
            });
        }

        Ok(results)
    }

    /// Retrieves only dice rolls from the database
    pub async fn get_dice_rolls(&self) -> Result<Vec<RollResult>> {
        let mut stmt = self
            .conn
            .prepare("SELECT roll_type, sides, result, timestamp FROM rolls WHERE roll_type = 'dice' ORDER BY timestamp DESC")
            .await
            .context("Failed to prepare query")?;

        let mut rows = stmt.query(()).await.context("Failed to execute query")?;

        let mut results = Vec::new();

        while let Some(row) = rows.next().await? {
            let sides: Option<i64> = row.get(1)?;
            let result: i64 = row.get(2)?;
            let timestamp: i64 = row.get(3)?;

            results.push(RollResult {
                roll_type: RollType::Dice {
                    sides: sides.unwrap_or(6) as u32,
                },
                result: result as u32,
                timestamp,
            });
        }

        Ok(results)
    }

    /// Retrieves only coin flips from the database
    pub async fn get_coin_flips(&self) -> Result<Vec<RollResult>> {
        let mut stmt = self
            .conn
            .prepare("SELECT roll_type, sides, result, timestamp FROM rolls WHERE roll_type = 'coin' ORDER BY timestamp DESC")
            .await
            .context("Failed to prepare query")?;

        let mut rows = stmt.query(()).await.context("Failed to execute query")?;

        let mut results = Vec::new();

        while let Some(row) = rows.next().await? {
            let result: i64 = row.get(2)?;
            let timestamp: i64 = row.get(3)?;

            results.push(RollResult {
                roll_type: RollType::Coin,
                result: result as u32,
                timestamp,
            });
        }

        Ok(results)
    }

    /// Retrieves the most recent N rolls
    pub async fn get_recent_rolls(&self, limit: u32) -> Result<Vec<RollResult>> {
        let mut stmt = self
            .conn
            .prepare("SELECT roll_type, sides, result, timestamp FROM rolls ORDER BY timestamp DESC LIMIT ?1")
            .await
            .context("Failed to prepare query")?;

        let mut rows = stmt
            .query([limit as i64])
            .await
            .context("Failed to execute query")?;

        let mut results = Vec::new();

        while let Some(row) = rows.next().await? {
            let roll_type_str: String = row.get(0)?;
            let sides: Option<i64> = row.get(1)?;
            let result: i64 = row.get(2)?;
            let timestamp: i64 = row.get(3)?;

            let roll_type = match roll_type_str.as_str() {
                "coin" => RollType::Coin,
                "dice" => RollType::Dice {
                    sides: sides.unwrap_or(6) as u32,
                },
                _ => RollType::Dice { sides: 6 },
            };

            results.push(RollResult {
                roll_type,
                result: result as u32,
                timestamp,
            });
        }

        Ok(results)
    }

    /// Clears all rolls from the database
    pub async fn clear_all_rolls(&self) -> Result<()> {
        self.conn
            .execute("DELETE FROM rolls", ())
            .await
            .context("Failed to clear rolls")?;
        Ok(())
    }

    /// Gets the count of all rolls in the database
    pub async fn get_roll_count(&self) -> Result<i64> {
        let mut stmt = self
            .conn
            .prepare("SELECT COUNT(*) FROM rolls")
            .await
            .context("Failed to prepare query")?;

        let mut rows = stmt.query(()).await.context("Failed to execute query")?;

        if let Some(row) = rows.next().await? {
            let count: i64 = row.get(0)?;
            Ok(count)
        } else {
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_database_operations() {
        let db = RollDatabase::new(":memory:", None).await.unwrap();

        // Test saving a roll
        let roll = RollResult {
            roll_type: RollType::Dice { sides: 6 },
            result: 4,
            timestamp: 1234567890,
        };

        db.save_roll(&roll).await.unwrap();

        // Test retrieving rolls
        let rolls = db.get_all_rolls().await.unwrap();
        assert_eq!(rolls.len(), 1);
        assert_eq!(rolls[0].result, 4);

        // Test count
        let count = db.get_roll_count().await.unwrap();
        assert_eq!(count, 1);

        // Test clearing
        db.clear_all_rolls().await.unwrap();
        let count = db.get_roll_count().await.unwrap();
        assert_eq!(count, 0);
    }
}
