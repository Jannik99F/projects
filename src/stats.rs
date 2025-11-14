use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Statistics {
    pub count: usize,
    pub sum: f64,
    pub mean: f64,
    pub median: f64,
    pub min: u32,
    pub max: u32,
    pub mode: Option<u32>,
}

/// Calculates statistics from a collection of roll results
pub fn calculate_statistics(results: &[u32]) -> Option<Statistics> {
    if results.is_empty() {
        return None;
    }

    let count = results.len();
    let sum: u32 = results.iter().sum();
    let mean = sum as f64 / count as f64;

    // Calculate median
    let mut sorted = results.to_vec();
    sorted.sort_unstable();
    let median = if count % 2 == 0 {
        let mid = count / 2;
        (sorted[mid - 1] + sorted[mid]) as f64 / 2.0
    } else {
        sorted[count / 2] as f64
    };

    let min = *sorted.first().unwrap();
    let max = *sorted.last().unwrap();

    // Calculate mode (most frequent value)
    let mode = calculate_mode(&sorted);

    Some(Statistics {
        count,
        sum: sum as f64,
        mean,
        median,
        min,
        max,
        mode,
    })
}

/// Finds the mode (most frequent value) in a sorted vector
fn calculate_mode(sorted_values: &[u32]) -> Option<u32> {
    if sorted_values.is_empty() {
        return None;
    }

    let mut max_count = 0;
    let mut mode_value = sorted_values[0];
    let mut current_count = 1;

    for i in 1..sorted_values.len() {
        if sorted_values[i] == sorted_values[i - 1] {
            current_count += 1;
        } else {
            if current_count > max_count {
                max_count = current_count;
                mode_value = sorted_values[i - 1];
            }
            current_count = 1;
        }
    }

    // Check the last sequence
    if current_count > max_count {
        max_count = current_count;
        mode_value = sorted_values[sorted_values.len() - 1];
    }

    // Only return mode if it appears more than once
    if max_count > 1 {
        Some(mode_value)
    } else {
        None
    }
}

impl Statistics {
    /// Formats the statistics as a readable string
    pub fn format(&self) -> String {
        let mode_str = match self.mode {
            Some(m) => m.to_string(),
            None => "None".to_string(),
        };

        format!(
            "Count: {}\nSum: {}\nMean: {:.2}\nMedian: {:.2}\nMin: {}\nMax: {}\nMode: {}",
            self.count, self.sum, self.mean, self.median, self.min, self.max, mode_str
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_statistics() {
        let results = vec![1, 2, 3, 4, 5];
        let stats = calculate_statistics(&results).unwrap();
        assert_eq!(stats.count, 5);
        assert_eq!(stats.sum, 15.0);
        assert_eq!(stats.mean, 3.0);
        assert_eq!(stats.median, 3.0);
        assert_eq!(stats.min, 1);
        assert_eq!(stats.max, 5);
    }

    #[test]
    fn test_median_even_count() {
        let results = vec![1, 2, 3, 4];
        let stats = calculate_statistics(&results).unwrap();
        assert_eq!(stats.median, 2.5);
    }

    #[test]
    fn test_mode() {
        let results = vec![1, 2, 2, 3, 3, 3, 4];
        let stats = calculate_statistics(&results).unwrap();
        assert_eq!(stats.mode, Some(3));
    }

    #[test]
    fn test_no_mode() {
        let results = vec![1, 2, 3, 4, 5];
        let stats = calculate_statistics(&results).unwrap();
        assert_eq!(stats.mode, None);
    }

    #[test]
    fn test_empty_results() {
        let results: Vec<u32> = vec![];
        assert!(calculate_statistics(&results).is_none());
    }
}
