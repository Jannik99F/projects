use rand::Rng;
use anyhow::{Result, bail};

/// Generates a weighted random selection from a list of outcomes
///
/// # Arguments
/// * `weights` - A slice of weights corresponding to each outcome
///
/// # Returns
/// The index of the selected outcome
pub fn weighted_choice(weights: &[f64]) -> Result<usize> {
    if weights.is_empty() {
        bail!("Weights cannot be empty");
    }

    if weights.iter().any(|&w| w < 0.0) {
        bail!("Weights must be non-negative");
    }

    let total: f64 = weights.iter().sum();
    if total <= 0.0 {
        bail!("Sum of weights must be positive");
    }

    let mut rng = rand::thread_rng();
    let mut random_value: f64 = rng.gen_range(0.0..total);

    for (index, &weight) in weights.iter().enumerate() {
        random_value -= weight;
        if random_value <= 0.0 {
            return Ok(index);
        }
    }

    // Fallback to last element (shouldn't happen due to floating point precision)
    Ok(weights.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weighted_choice() {
        let weights = vec![1.0, 2.0, 3.0];
        let result = weighted_choice(&weights);
        assert!(result.is_ok());
        let index = result.unwrap();
        assert!(index < 3);
    }

    #[test]
    fn test_empty_weights() {
        let weights: Vec<f64> = vec![];
        assert!(weighted_choice(&weights).is_err());
    }

    #[test]
    fn test_negative_weights() {
        let weights = vec![1.0, -1.0, 2.0];
        assert!(weighted_choice(&weights).is_err());
    }
}
