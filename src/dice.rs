use crate::weighted_random::weighted_choice;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RollType {
    Coin,
    Dice { sides: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollResult {
    pub roll_type: RollType,
    pub result: u32,
    pub timestamp: i64,
}

impl RollResult {
    pub fn new(roll_type: RollType, result: u32) -> Self {
        Self {
            roll_type,
            result,
            timestamp: chrono::Utc::now().timestamp(),
        }
    }
}

/// Represents a weighted coin with custom probabilities for heads and tails
#[derive(Debug, Clone)]
pub struct WeightedCoin {
    /// Weight for heads (default: 1.0 for fair coin)
    pub heads_weight: f64,
    /// Weight for tails (default: 1.0 for fair coin)
    pub tails_weight: f64,
}

impl WeightedCoin {
    /// Creates a new fair coin with equal probabilities
    pub fn new() -> Self {
        Self {
            heads_weight: 1.0,
            tails_weight: 1.0,
        }
    }

    /// Creates a new weighted coin with custom weights
    pub fn with_weights(heads_weight: f64, tails_weight: f64) -> Self {
        Self {
            heads_weight,
            tails_weight,
        }
    }

    /// Flips the coin and returns the result (0 = tails, 1 = heads)
    pub fn flip(&self) -> Result<u32> {
        let weights = vec![self.tails_weight, self.heads_weight];
        let result = weighted_choice(&weights)?;
        Ok(result as u32)
    }

    /// Flips the coin and returns a RollResult
    pub fn flip_result(&self) -> Result<RollResult> {
        let result = self.flip()?;
        Ok(RollResult::new(RollType::Coin, result))
    }
}

impl Default for WeightedCoin {
    fn default() -> Self {
        Self::new()
    }
}

/// Represents a weighted dice with custom probabilities for each face
#[derive(Debug, Clone)]
pub struct WeightedDice {
    /// Number of sides on the dice
    pub sides: u32,
    /// Weights for each side (if empty, uses uniform distribution)
    pub weights: Vec<f64>,
}

impl WeightedDice {
    /// Creates a new fair dice with the specified number of sides
    pub fn new(sides: u32) -> Self {
        Self {
            sides,
            weights: vec![1.0; sides as usize],
        }
    }

    /// Creates a new weighted dice with custom weights for each side
    ///
    /// # Arguments
    /// * `sides` - Number of sides on the dice
    /// * `weights` - Vector of weights for each side (must have length equal to sides)
    pub fn with_weights(sides: u32, weights: Vec<f64>) -> Result<Self> {
        if weights.len() != sides as usize {
            anyhow::bail!("Number of weights must match number of sides");
        }
        Ok(Self { sides, weights })
    }

    /// Rolls the dice and returns the result (1 to sides)
    pub fn roll(&self) -> Result<u32> {
        let index = weighted_choice(&self.weights)?;
        Ok((index + 1) as u32)
    }

    /// Rolls the dice and returns a RollResult
    pub fn roll_result(&self) -> Result<RollResult> {
        let result = self.roll()?;
        Ok(RollResult::new(RollType::Dice { sides: self.sides }, result))
    }

    /// Rolls the dice multiple times and returns a vector of results
    pub fn roll_multiple(&self, count: u32) -> Result<Vec<u32>> {
        (0..count).map(|_| self.roll()).collect()
    }

    /// Rolls the dice multiple times and returns a vector of RollResults
    pub fn roll_multiple_results(&self, count: u32) -> Result<Vec<RollResult>> {
        (0..count).map(|_| self.roll_result()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fair_coin() {
        let coin = WeightedCoin::new();
        let result = coin.flip();
        assert!(result.is_ok());
        assert!(result.unwrap() <= 1);
    }

    #[test]
    fn test_weighted_coin() {
        let coin = WeightedCoin::with_weights(10.0, 1.0);
        // With high weight on heads, we should get heads more often
        let mut heads_count = 0;
        for _ in 0..100 {
            if coin.flip().unwrap() == 1 {
                heads_count += 1;
            }
        }
        // Statistically, we should get more heads than tails
        assert!(heads_count > 50);
    }

    #[test]
    fn test_fair_dice() {
        let dice = WeightedDice::new(6);
        let result = dice.roll();
        assert!(result.is_ok());
        let value = result.unwrap();
        assert!(value >= 1 && value <= 6);
    }

    #[test]
    fn test_weighted_dice() {
        let weights = vec![0.0, 0.0, 0.0, 0.0, 0.0, 10.0]; // Always roll 6
        let dice = WeightedDice::with_weights(6, weights).unwrap();
        let result = dice.roll().unwrap();
        assert_eq!(result, 6);
    }

    #[test]
    fn test_multiple_rolls() {
        let dice = WeightedDice::new(6);
        let results = dice.roll_multiple(10);
        assert!(results.is_ok());
        assert_eq!(results.unwrap().len(), 10);
    }
}
