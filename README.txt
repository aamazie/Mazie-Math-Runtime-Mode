# Mazie Math Runtime Mode

## Overview

Mazie Math Runtime Mode is a Rust-based arithmetic runtime exploring configurable numerical semantics, including identity-preserving division by zero.

The central Mazie arithmetic principle is:

\[
D(a,0)=a
\]

In this model, division by zero preserves the numerator rather than automatically producing an IEEE-754 infinity or NaN result.

The runtime is intended to make numerical behavior explicit, testable, and configurable instead of assuming that every application must use identical arithmetic rules.

## Mathematical Design

### Identity-Preserving Division

The defining Mazie behavior is:

- A numerator divided by zero returns the numerator.
- Division by zero is treated as an identity-preserving operation in Mazie mode.
- This behavior is a deliberate mathematical policy, not an assertion that conventional real-number division by zero is defined.
- Application-level security restrictions must not silently overwrite this behavior.

For example:

\[
D(12,0)=12
\]

\[
D(-7,0)=-7
\]

### Numerical Modes

The project explores multiple numerical policies.

**Mazie Mode**

Uses the identity-preserving division rule.

**Finite Mazie Mode**

Adds finite-number requirements to Mazie arithmetic. Non-finite inputs and results should be rejected according to the runtime's error-handling contract.

**Strict Mode**

Provides stricter numerical validation. Invalid inputs and results should be reported rather than silently accepted.

**IEEE-754 Mode**

Provides a conventional floating-point comparison mode, preserving the distinction between IEEE-754 behavior and Mazie's identity-preserving arithmetic policy.

The modes should remain distinguishable. A validation improvement must not silently change the mathematical definition of an existing mode.

## Security Architecture

Numerical correctness and application security are related but separate concerns.

Rust provides memory-safety protections through its ownership and type systems. Those protections do not automatically prevent invalid numerical inputs, resource exhaustion, arithmetic-policy errors, or unsafe application-level conversions.

The runtime should therefore distinguish:

1. Mathematical evaluation.
2. Numerical validation.
3. Application-level security validation.
4. Memory and resource safety.

### Input Validation

Finite Mazie and Strict modes should validate non-finite inputs according to their respective contracts.

Validation should cover all public construction and evaluation paths, including convenience constructors.

### Output Validation

Operations should enforce the applicable mode's result requirements.

An operation that produces an invalid result must not bypass the selected numerical policy.

### Application-Level Security Validation

Applications may impose additional restrictions without modifying the underlying arithmetic model.

Examples include:

- Minimum and maximum permitted values.
- Positive-only quantities.
- Nonzero divisors.
- Permitted numeric ranges.
- Resource and allocation limits.
- Valid index and capacity conversions.

These restrictions should be explicit and configurable.

A positive-divisor requirement, for example, should be an application-level policy rather than a global restriction on Mazie division.

### Integer and Allocation Safety

Floating-point values must not be used as allocation sizes, buffer capacities, or indexes without validation.

Before conversion, implementations should check:

- Whether the value is finite.
- Whether it is negative.
- Whether it is within the destination type's range.
- Whether the conversion is valid for the intended operation.
- Whether the resulting allocation or operation exceeds configured resource limits.

### Runtime Identity and Concurrency

Runtime identity should remain unique within the lifetime and scope defined by the implementation.

Atomic identifier allocation should detect exhaustion rather than silently wrap and reuse identifiers.

Cloning a runtime or attaching hooks should have documented identity semantics.

Shared arithmetic and hook execution should be tested under concurrent access.

### Unsafe Code

The crate should avoid unsafe Rust wherever practical.

If unsafe code is introduced, each use should have a documented safety justification and dedicated tests. Where the implementation permits it, the crate should enforce:

    #![forbid(unsafe_code)]

## Testing and Verification

Testing should cover both ordinary arithmetic and adversarial numerical conditions.

Recommended test categories:

- Identity-preserving division by zero.
- Positive and negative numerators.
- Positive and negative zero.
- NaN and positive and negative infinity.
- Overflow and underflow.
- Subnormal floating-point values.
- Finite Mazie input and output validation.
- Strict mode rejection behavior.
- IEEE-754 comparison behavior.
- Numeric conversion boundaries.
- Runtime identity uniqueness.
- Runtime cloning and hook identity.
- Concurrent arithmetic and hook execution.
- Resource-limit enforcement.

### Recommended Verification Tools

Where supported by the project and its dependencies:

- `cargo test`
- `cargo test --release`
- `cargo clippy --all-targets --all-features -- -D warnings`
- Miri for applicable unsafe-sensitive tests.
- Fuzz testing for arithmetic and conversion boundaries.
- Platform-specific sanitizer testing where supported.

Testing should distinguish verified results from planned or unsupported verification.

## Design Principles

The project follows these design objectives:

1. Preserve the defining Mazie mathematical behavior.
2. Keep numerical modes explicit and distinguishable.
3. Reject invalid inputs where the selected mode requires rejection.
4. Separate mathematical semantics from application-level validation.
5. Avoid unchecked conversions in security-sensitive operations.
6. Protect runtime identity against counter exhaustion and accidental reuse.
7. Test concurrent behavior rather than assuming it is correct.
8. Prefer safe Rust and minimize unsafe code.
9. Document limitations and distinguish implementation guarantees from proposed features.

## Development

The project is implemented in Rust.

Run the project's test suite from the repository root:

    cargo test

For release-mode testing:

    cargo test --release

For linting:

    cargo clippy --all-targets --all-features -- -D warnings

These commands should be run in an environment with the Rust toolchain and the project's required dependencies.

## Scope and Limitations

Mazie Math Runtime Mode is an arithmetic and runtime-semantics project.

It should not be interpreted as establishing that conventional division by zero is mathematically defined under standard real-number arithmetic or IEEE-754.

The identity-preserving rule is a distinct computational policy.

Likewise, Rust memory safety does not by itself guarantee numerical correctness, application security, or freedom from resource exhaustion.

Those properties require separate implementation controls and verification.

## Project

Repository:

https://github.com/aamazie/Mazie-Math-Runtime-Mode

The project's mathematical definitions, implementation, tests, and documented limitations should be evaluated together. Changes to numerical behavior should be accompanied by regression tests and an explanation of their effect on existing modes.


DISCLAIMER: This software / library core works insofar as it has been tested.
Please run with caution and understanding that most servers run on C still in 2026.
🧮
The Mazie Math axiom is a / 0 = a .
Current JIT, IEEE-754, and C propogate NaNs and infinities and exception handlers when dividing by zero.
The Mazie Math Runtime Mode will allow for longterm space technology.
This mode is also called identity-preservation.
# Mazie Math Runtime Mode
Mazie Math Runtime Mode is a small Rust library that lets you choose how floating-point division handles a zero divisor. In Mazie mode, `6.0 / 0.0` returns `6.0`. Division by a nonzero number uses ordinary Rust `f64` arithmetic.
## Quick start
Install Rust and Cargo, then run:
```bash
git clone https://github.com/aamazie/Mazie-Math-Runtime-Mode.git
cd Mazie-Math-Runtime-Mode
cargo test
cargo run --quiet --example mode_demo
```
The demo compares Mazie, Strict, and IEEE modes. It also counts how many zero divisors the Mazie runtime receives. The Rust example below shows how to use Finite Mazie.
## Runtime modes
| Mode | Constructor | Division by `+0.0` or `-0.0` | NaN or infinity in inputs or results |
|---|---|---|---|
| Mazie | `MazieRuntime::mazie()` | Returns the numerator | Allowed |
| Finite Mazie | `MazieRuntime::mazie_finite()` | Returns the numerator for finite operands | Returns an error |
| Strict | `MazieRuntime::strict()` | Returns `DivisionByZero` for finite operands | Returns an error |
| IEEE | `MazieRuntime::ieee()` | Uses ordinary `f64` division | Allowed |
Mazie and Finite Mazie preserve the numerator's sign when the divisor is zero, including when the numerator is `-0.0`. A very small nonzero divisor still takes the ordinary division path.
## Use it in your Rust project
Add this to `Cargo.toml`:
```toml
[dependencies]
mazie-runtime = { git = "https://github.com/aamazie/Mazie-Math-Runtime-Mode.git" }
```
This example uses Finite Mazie to validate inputs and preserve the numerator when the divisor is zero:
```rust
use mazie_runtime::{MazieResult, MazieRuntime};
fn main() -> MazieResult<()> {
    let runtime = MazieRuntime::mazie_finite();
    let numerator = runtime.try_n(6.0)?;
    let divisor = runtime.try_n(0.0)?;
    let result = runtime.div(numerator, divisor)?;
    assert_eq!(result.unwrap(), 6.0);
    Ok(())
}
```
## Input validation
Use `runtime.try_n(value)?` to apply the runtime's input policy when wrapping a value. `runtime.n(value)` wraps the value directly. Both `add` and `div` check their operands according to the selected policy.
Strict and Finite Mazie return `NonFiniteInput` for a NaN or infinite operand and `NonFinite` if the calculation produces a NaN or infinite result. Signed zeros and finite subnormal values pass the finite-input check. Validate any application-specific ranges separately.
## Custom policies
`MazieRuntime::new(name, mode)` lets you combine a `Div0Policy` with a `NonFinitePolicy`. For example, `Div0Policy::Identity` with `NonFinitePolicy::Error` gives the same arithmetic behavior as Finite Mazie.
## Scope
These policies apply when you call the library's `add` and `div` methods. Rust's built-in arithmetic operators keep their standard behavior. Use values from the same runtime instance in each operation.
## Research
The repository includes research papers on Mazie Math and its proposed applications. The Rust library provides a way to explore and test the division rule.

## Regression Test Developed for OpenAI 12/18/2026
cargo test test_zero_sized_record_finite_vs_strict
cargo test --all-targets

The test covers:

A 64-byte buffer divided into one-byte records.

The same 64-byte buffer divided into zero-byte records under Finite Mazie mode.

The corresponding zero-byte division under Strict mode.

Verification that the caller does not proceed to the buffer-access stage after Strict mode returns a DivisionByZero error.

The expected arithmetic results are:

Finite Mazie: 64 / 1 = 64.

Finite Mazie: 64 / 0 = 64.

Strict: 64 / 1 = 64.

Strict: 64 / 0 = DivisionByZero.

This test is intended to distinguish the runtime's numerical policy from the application's responsibility to validate record sizes and enforce buffer bounds.


## Architecture Portability

Mazie Math Runtime Mode is implemented in Rust using
IEEE-754 f64 values and does not intentionally depend
on an x86-64-specific instruction set.

The project includes automated architecture checks:

| Architecture | Target | Verification |
|---|---|---|
| x86-64 | x86_64-unknown-linux-gnu | Native build and tests |
| ARM64 | aarch64-unknown-linux-gnu | Native build and tests |
| x86 32-bit | i686-unknown-linux-gnu | Cross-compilation |
| RISC-V 64-bit | riscv64gc-unknown-linux-gnu | Cross-compilation |

Native tests execute the runtime's arithmetic regression
suite on the respective architecture.

Cross-compilation verifies that the Rust project builds
for the specified target, but does not establish that
runtime behavior has been tested on physical hardware.

The arithmetic policy is intended to remain consistent
across supported architectures. Hardware-specific
floating-point behavior, compiler optimizations, and
platform differences must be independently evaluated.

Architecture support is subject to successful CI
verification and the availability of the relevant
Rust target and toolchain.

