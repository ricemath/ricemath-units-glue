package unitsglue

// Version is the version shared with the Rust crate.
const Version = "0.1.1"

// Float admits both supported floating-point types, including named types.
type Float interface{ ~float32 | ~float64 }
