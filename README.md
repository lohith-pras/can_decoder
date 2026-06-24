# can_decoder

A CLI tool that parses candump-style CAN bus logs and DBC files, decodes raw
payloads into named, scaled physical signal values, and exports results to CSV.

## What it does

1. Reads a candump log file (one frame per line)
2. Parses a DBC file for signal definitions
3. Matches frames to signals, extracts bits, applies scaling
4. Outputs decoded values as CSV

## Input formats

**candump log**
```
(1700000000.123456) can0 123#DEADBEEF
```

**DBC (work in progress)**
```
BO_ 291 EngineData: 8 Vector__XXX
 SG_ EngineSpeed : 0|16@1+ (0.1,0) [0|6500] "rpm"
```

## Usage

```bash
# not yet implemented - planned CLI interface
can_decoder --log path/to/log.log --dbc path/to/db.dbc --output out.csv
```

## Project status

| Milestone | Status |
|-----------|--------|
| M1: candump log parser | done |
| M2: DBC file parser | in progress |
| M3: decoder (bit extraction + scaling) | pending |
| M4: CSV export | pending |
| Stretch: Parquet, rayon, PyO3 | pending |

## Build

```bash
cargo build
cargo test
```

## Requirements

- Rust 1.70+
- No external dependencies yet (std only)

## License

MIT