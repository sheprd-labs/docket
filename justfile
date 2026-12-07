set shell := ["bash", "-euo", "pipefail", "-c"]

# Run all quick verification checks.
ci: check-file-size clippy test

# Run the test suite across the entire workspace.
test:
    cargo test --workspace

# Run clippy with warnings denied across all targets.
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Format check.
fmt-check:
    cargo fmt --all -- --check

# Enforce the 1,000-line ceiling on source files (tests included).
check-file-size:
    #!/usr/bin/env bash
    set -euo pipefail
    max_lines=1000
    status=0
    while IFS= read -r -d '' file; do
        lines=$(wc -l < "$file" | tr -d ' ')
        if (( lines > max_lines )); then
            echo "ERROR: $file has $lines lines (limit: $max_lines)" >&2
            status=1
        fi
    done < <(find crates skills -type f \( -name '*.rs' -o -name '*.py' -o -name '*.sh' -o -name '*.ts' -o -name '*.sql' \) -print0 2>/dev/null)
    exit "$status"

# Run the local server binary.
run-server:
    cargo run -p docket-server
