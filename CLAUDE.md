# Unary Ops

Two blanket-implemented traits over `Not` and `Neg`, `no_std`, no dependencies.

## Size limit

Tracked Rust stays under 50k lines; the pre-push hook warns there and fails at 100k. Past
the warning, split a module into its own crate instead of raising the limit.
