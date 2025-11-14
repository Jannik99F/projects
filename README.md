# Weighted Dice and Coin Simulator

A powerful Rust-based simulator for weighted dice rolls and coin flips with persistent storage using Turso database. Supports both native CLI and WebAssembly (WASM) for browser integration.

## Features

- **Weighted Probabilities**: Customize the probability of each outcome for dice and coins
- **Multiple Rolls**: Roll multiple dice or flip multiple coins in a single command
- **Persistent Storage**: All results are stored in a Turso database (libSQL)
- **Statistical Analysis**: Calculate mean, median, mode, min, max, and distribution
- **WASM Support**: Run in the browser via WebAssembly
- **CLI Interface**: User-friendly command-line interface
- **Local or Remote DB**: Use local SQLite or connect to Turso cloud database

## Installation

### Prerequisites

- Rust 1.70 or later
- Cargo

### Build from Source

```bash
git clone <repository-url>
cd weighted-dice-simulator
cargo build --release
```

The binary will be available at `target/release/weighted-dice-simulator`

### Build for WASM

```bash
# Install wasm-pack if you haven't already
cargo install wasm-pack

# Build for web
wasm-pack build --target web

# Build for Node.js
wasm-pack build --target nodejs
```

## Usage

### Command Line Interface

#### Flip a Coin

```bash
# Fair coin (50/50)
weighted-dice-simulator coin

# Flip 10 times
weighted-dice-simulator coin --count 10

# Weighted coin (70% heads, 30% tails)
weighted-dice-simulator coin --heads-weight 2.333 --tails-weight 1.0 --count 100
```

#### Roll a Dice

```bash
# Roll a fair 6-sided dice
weighted-dice-simulator dice

# Roll a 20-sided dice
weighted-dice-simulator dice --sides 20

# Roll 5 times
weighted-dice-simulator dice --count 5

# Weighted dice (heavily favor rolling a 6)
weighted-dice-simulator dice --sides 6 --weights "1.0,1.0,1.0,1.0,1.0,10.0"

# Roll a weighted 4-sided dice 100 times
weighted-dice-simulator dice --sides 4 --weights "1.0,2.0,3.0,4.0" --count 100
```

#### View Statistics

```bash
# Statistics for all rolls
weighted-dice-simulator stats

# Statistics for only dice rolls
weighted-dice-simulator stats --filter dice

# Statistics for only coin flips
weighted-dice-simulator stats --filter coin
```

#### List Recent Rolls

```bash
# Show last 10 rolls
weighted-dice-simulator list

# Show last 50 rolls
weighted-dice-simulator list --limit 50
```

#### Other Commands

```bash
# Show total count of rolls
weighted-dice-simulator count

# Clear all stored rolls
weighted-dice-simulator clear
```

### Database Configuration

#### Local Database (Default)

By default, the application uses a local SQLite database file:

```bash
weighted-dice-simulator coin  # Uses rolls.db in current directory
```

You can specify a custom database file:

```bash
weighted-dice-simulator --db-url /path/to/my-rolls.db coin
```

#### Turso Cloud Database

To use a Turso cloud database:

1. Create a database at [turso.tech](https://turso.tech)
2. Get your database URL and auth token
3. Run with environment variable or flag:

```bash
# Using environment variable
export TURSO_AUTH_TOKEN="your-token-here"
weighted-dice-simulator --db-url "libsql://your-db.turso.io" coin

# Or pass token directly
weighted-dice-simulator --db-url "libsql://your-db.turso.io" --auth-token "your-token" coin
```

### WebAssembly Usage

After building with `wasm-pack`, you can use the library in JavaScript:

```javascript
import init, { WasmCoin, WasmDice, WasmStats } from './pkg/weighted_dice_simulator.js';

await init();

// Flip a fair coin
const coin = new WasmCoin();
const result = coin.flip(); // 0 or 1
const resultString = coin.flipString(); // "Heads" or "Tails"

// Create a weighted coin
const weightedCoin = WasmCoin.withWeights(2.0, 1.0); // 2:1 heads:tails
console.log(weightedCoin.flipString());

// Roll a fair 6-sided dice
const dice = new WasmDice(6);
const roll = dice.roll(); // 1-6

// Create a weighted dice
const weightedDice = WasmDice.withWeights(6, [1.0, 1.0, 1.0, 1.0, 1.0, 10.0]);
console.log(weightedDice.roll()); // Likely to roll 6

// Roll multiple times
const results = dice.rollMultiple(100);

// Calculate statistics
const stats = WasmStats.fromResults(results);
console.log(`Mean: ${stats.mean}`);
console.log(`Median: ${stats.median}`);
console.log(`Mode: ${stats.mode}`);
console.log(stats.toString());
```

### Example HTML Usage

```html
<!DOCTYPE html>
<html>
<head>
    <title>Dice Simulator</title>
</head>
<body>
    <h1>Weighted Dice Simulator</h1>
    <button id="rollBtn">Roll Dice</button>
    <div id="result"></div>

    <script type="module">
        import init, { WasmDice } from './pkg/weighted_dice_simulator.js';

        await init();

        const dice = new WasmDice(6);

        document.getElementById('rollBtn').addEventListener('click', () => {
            const roll = dice.roll();
            document.getElementById('result').textContent = `You rolled: ${roll}`;
        });
    </script>
</body>
</html>
```

## Architecture

### Modules

- **weighted_random**: Core weighted random selection algorithm
- **dice**: Dice and coin models with weight support
- **database**: Turso/libSQL database integration
- **stats**: Statistical calculations (mean, median, mode, etc.)
- **main**: CLI interface
- **lib**: WASM bindings

### Data Storage

All rolls are stored in a SQLite/libSQL database with the following schema:

```sql
CREATE TABLE rolls (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    roll_type TEXT NOT NULL,      -- "coin" or "dice"
    sides INTEGER,                 -- Number of sides (for dice)
    result INTEGER NOT NULL,       -- The actual result
    timestamp INTEGER NOT NULL     -- Unix timestamp
);
```

## Testing

Run the test suite:

```bash
cargo test
```

Run with coverage:

```bash
cargo tarpaulin
```

## Examples

### Simulate 1000 weighted coin flips

```bash
# 75% chance of heads
weighted-dice-simulator coin --heads-weight 3.0 --tails-weight 1.0 --count 1000
weighted-dice-simulator stats --filter coin
```

Expected output:
```
Flipping coin 1000 time(s)...
...
Results saved to database!

Statistics for 1000 rolls:
Filter: coin

Count: 1000
Sum: 750
Mean: 0.75
Median: 1.00
Min: 0
Max: 1
Mode: 1

Coin Distribution:
Heads: 748 (74.80%)
Tails: 252 (25.20%)
```

### Roll a loaded dice

```bash
# 6 has 5x probability of other faces
weighted-dice-simulator dice --sides 6 --weights "1.0,1.0,1.0,1.0,1.0,5.0" --count 60
weighted-dice-simulator stats --filter dice
```

## Performance

- **CLI**: Handles thousands of rolls per second
- **Database**: Efficient batch insertions
- **WASM**: Optimized with LTO and size optimization (opt-level = "z")

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is open source and available under the MIT License.

## Turso Database Information

This project uses [Turso](https://turso.tech), a libSQL database platform that offers:
- Edge database deployment
- Multi-region replication
- Built on SQLite
- Remote and embedded support

For more information, visit the [Turso GitHub repository](https://github.com/tursodatabase/turso).
