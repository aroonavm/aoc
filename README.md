# Links
1. Solution megathreads: https://www.reddit.com/r/adventofcode/wiki/archives/solution_megathreads/2025/

# Outputs
Input/processing/total times are usually outputted with this code:
```rust
println!("input_time={}µs", io_time.elapsed().as_micros());
println!("processing_time={}µs", processing_time.elapsed().as_micros());
println!("total_time={}µs", total_time.elapsed().as_micros());
```
Sample output:
```text
input_time=200µs
processing_time=150µs
total_time=100µs
```

# Running benchmark shell script
Run this from the root of the repo:
```shell
./bench.sh "cargo run --release --bin 2025_day1_sol4" 50
```
This will average the times for input, processing and total time across 50 runs.

# Profiling
After setting up [Samply](https://github.com/mstange/samply), run this to see the profile:
```shell
rm -rf target/ && cargo build --profile profiling --bin 2025_day1_sol4 && samply record ./target/profiling/2025_day1_sol4
```
