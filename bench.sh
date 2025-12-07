#!/usr/bin/env bash

cmd="$1"
runs="$2"

if [[ -z "$cmd" || -z "$runs" ]]; then
    echo "Usage: ./bench.sh \"./your_program\" 50"
    exit 1
fi

# Accumulators
input_total=0
input_count=0

proc_total=0
proc_count=0

total_total=0
total_count=0

for i in $(seq 1 "$runs"); do
    output="$(eval "$cmd")"

    # ---- Extract Input time ----
    # Matches: input_time=123µs
    if [[ "$output" =~ input_time=([0-9]+)µs ]]; then
        input_time="${BASH_REMATCH[1]}"
        input_total=$((input_total + input_time))
        input_count=$((input_count + 1))
        echo "Run $i: Input = ${input_time}µs"
    else
        echo "Run $i: Input time missing (ignored)"
    fi

    # ---- Extract Processing time ----
    # Matches: processing_time=456µs
    if [[ "$output" =~ processing_time=([0-9]+)µs ]]; then
        proc_time="${BASH_REMATCH[1]}"
        proc_total=$((proc_total + proc_time))
        proc_count=$((proc_count + 1))
        echo "Run $i: Processing = ${proc_time}µs"
    else
        echo "Run $i: Processing time missing (ignored)"
    fi

    # ---- Extract Total time ----
    # Matches: total_time=789µs
    if [[ "$output" =~ total_time=([0-9]+)µs ]]; then
        total_time="${BASH_REMATCH[1]}"
    else
        total_time=""
    fi

    if [[ -n "$total_time" ]]; then
        total_total=$((total_total + total_time))
        total_count=$((total_count + 1))
        echo "Run $i: Total = ${total_time}µs"
    else
        echo "Run $i: Total time missing (ignored)"
    fi

    echo ""
done

echo "========== Averages =========="

if (( input_count > 0 )); then
    echo "Average Input time:      $((input_total / input_count)) µs (averaged over $input_count runs)"
else
    echo "Average Input time:         No valid runs"
fi

if (( proc_count > 0 )); then
    echo "Average Processing time: $((proc_total / proc_count)) µs (averaged over $proc_count runs)"
else
    echo "Average Processing time: No valid runs"
fi

if (( total_count > 0 )); then
    echo "Average Total time:      $((total_total / total_count)) µs (averaged over $total_count runs)"
else
    echo "Average Total time:      No valid runs"
fi
