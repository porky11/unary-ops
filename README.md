# Unary Ops — postfix in-place `toggle` and `negate` for any `Not` or `Neg` type

`!x` and `-x` return a new value, so flipping a variable in place reads `x = !x`. This
crate adds the missing method form: `x.toggle()` and `x.negate()`.

```rust
use unary_ops::{Negate, Toggle};

let mut flag = true;
flag.toggle();
assert!(!flag);

let mut value = 5;
value.negate();
assert_eq!(value, -5);
```

The traits are blanket-implemented for every `Copy` type implementing `Not` or `Neg`,
including the primitives. The crate is `no_std`.

## Notes

The tracked hooks under `.githooks` are not active in a fresh clone. Install them once per
working copy:

    git config core.hooksPath .githooks

## License

MIT OR Apache-2.0
