pub mod database;
pub mod dice;
pub mod stats;
pub mod weighted_random;

// WASM-specific code - only compile for WASM target
#[cfg(target_arch = "wasm32")]
mod wasm {
    use crate::dice::{WeightedCoin, WeightedDice};
    use crate::stats::calculate_statistics;
    use wasm_bindgen::prelude::*;
    use web_sys::console;

    /// WASM-compatible wrapper for coin flips
    #[wasm_bindgen]
    pub struct WasmCoin {
        coin: WeightedCoin,
    }

    #[wasm_bindgen]
    impl WasmCoin {
        /// Creates a new fair coin
        #[wasm_bindgen(constructor)]
        pub fn new() -> Self {
            Self {
                coin: WeightedCoin::new(),
            }
        }

        /// Creates a new weighted coin
        #[wasm_bindgen(js_name = withWeights)]
        pub fn with_weights(heads_weight: f64, tails_weight: f64) -> Self {
            Self {
                coin: WeightedCoin::with_weights(heads_weight, tails_weight),
            }
        }

        /// Flips the coin and returns 0 for tails, 1 for heads
        pub fn flip(&self) -> Result<u32, JsValue> {
            self.coin
                .flip()
                .map_err(|e| JsValue::from_str(&e.to_string()))
        }

        /// Flips the coin and returns "Heads" or "Tails"
        #[wasm_bindgen(js_name = flipString)]
        pub fn flip_string(&self) -> Result<String, JsValue> {
            let result = self
                .coin
                .flip()
                .map_err(|e| JsValue::from_str(&e.to_string()))?;
            Ok(if result == 1 {
                "Heads".to_string()
            } else {
                "Tails".to_string()
            })
        }
    }

    /// WASM-compatible wrapper for dice rolls
    #[wasm_bindgen]
    pub struct WasmDice {
        dice: WeightedDice,
    }

    #[wasm_bindgen]
    impl WasmDice {
        /// Creates a new fair dice
        #[wasm_bindgen(constructor)]
        pub fn new(sides: u32) -> Self {
            Self {
                dice: WeightedDice::new(sides),
            }
        }

        /// Creates a new weighted dice
        #[wasm_bindgen(js_name = withWeights)]
        pub fn with_weights(sides: u32, weights: Vec<f64>) -> Result<WasmDice, JsValue> {
            let dice = WeightedDice::with_weights(sides, weights)
                .map_err(|e| JsValue::from_str(&e.to_string()))?;
            Ok(Self { dice })
        }

        /// Rolls the dice and returns the result
        pub fn roll(&self) -> Result<u32, JsValue> {
            self.dice
                .roll()
                .map_err(|e| JsValue::from_str(&e.to_string()))
        }

        /// Rolls the dice multiple times
        #[wasm_bindgen(js_name = rollMultiple)]
        pub fn roll_multiple(&self, count: u32) -> Result<Vec<u32>, JsValue> {
            self.dice
                .roll_multiple(count)
                .map_err(|e| JsValue::from_str(&e.to_string()))
        }
    }

    /// WASM-compatible statistics calculator
    #[wasm_bindgen]
    pub struct WasmStats {
        count: usize,
        sum: f64,
        mean: f64,
        median: f64,
        min: u32,
        max: u32,
        mode: Option<u32>,
    }

    #[wasm_bindgen]
    impl WasmStats {
        /// Calculates statistics from an array of numbers
        #[wasm_bindgen(js_name = fromResults)]
        pub fn from_results(results: Vec<u32>) -> Option<WasmStats> {
            let stats = calculate_statistics(&results)?;
            Some(WasmStats {
                count: stats.count,
                sum: stats.sum,
                mean: stats.mean,
                median: stats.median,
                min: stats.min,
                max: stats.max,
                mode: stats.mode,
            })
        }

        /// Gets the count of results
        #[wasm_bindgen(getter)]
        pub fn count(&self) -> usize {
            self.count
        }

        /// Gets the sum of results
        #[wasm_bindgen(getter)]
        pub fn sum(&self) -> f64 {
            self.sum
        }

        /// Gets the mean of results
        #[wasm_bindgen(getter)]
        pub fn mean(&self) -> f64 {
            self.mean
        }

        /// Gets the median of results
        #[wasm_bindgen(getter)]
        pub fn median(&self) -> f64 {
            self.median
        }

        /// Gets the minimum value
        #[wasm_bindgen(getter)]
        pub fn min(&self) -> u32 {
            self.min
        }

        /// Gets the maximum value
        #[wasm_bindgen(getter)]
        pub fn max(&self) -> u32 {
            self.max
        }

        /// Gets the mode (if exists)
        #[wasm_bindgen(getter)]
        pub fn mode(&self) -> Option<u32> {
            self.mode
        }

        /// Formats the statistics as a string
        #[wasm_bindgen(js_name = toString)]
        pub fn to_string_wasm(&self) -> String {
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

    /// Initialize the WASM module
    #[wasm_bindgen(start)]
    pub fn init() {
        console_error_panic_hook::set_once();
        console::log_1(&"Weighted Dice Simulator WASM module initialized".into());
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm::*;
