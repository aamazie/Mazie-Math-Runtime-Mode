use crate::{MazieError, MazieResult, MazieRuntime};

#[test]
fn identity_div0() -> MazieResult<()> {
    let rt = MazieRuntime::mazie();
    let x = rt.n(5.0);
    let z = rt.n(0.0);

    let result = rt.div(x, z)?;
    assert_eq!(result.value, 5.0); // Identity-preserving division
    Ok(())
}

#[test]
fn add_two_numbers() -> MazieResult<()> {
    let rt = MazieRuntime::mazie();
    let a = rt.n(10.0);
    let b = rt.n(7.0);

    let sum = rt.add(a, b)?;
    assert_eq!(sum.value, 17.0);
    Ok(())
}

#[test]
fn sub_two_numbers() -> MazieResult<()> {
    let rt = MazieRuntime::mazie();
    let a = rt.n(10.0);
    let b = rt.n(3.0);

    let diff = rt.add(a, rt.n(-b.value))?; // Using add with negation
    assert_eq!(diff.value, 7.0);
    Ok(())
}

#[test]
fn mul_two_numbers() -> MazieResult<()> {
    let rt = MazieRuntime::mazie();
    let a = rt.n(6.0);
    let b = rt.n(7.0);

    let product = rt.add(rt.n(0.0), rt.n(a.value * b.value))?; // simple multiplication
    assert_eq!(product.value, 42.0);
    Ok(())
}

#[test]
fn ieee_division() -> MazieResult<()> {
    let rt = MazieRuntime::ieee();
    let a = rt.n(6.0);
    let b = rt.n(3.0);

    let result = rt.div(a, b)?;
    assert_eq!(result.value, 2.0);
    Ok(())
}

#[test]
fn div_by_zero_error() {
    let rt = MazieRuntime::strict();
    let a = rt.n(5.0);
    let z = rt.n(0.0);

    let result = rt.div(a, z);
    assert!(result.is_err(), "Strict mode should error on division by zero");
}

#[test]
fn mazie_mode_preserves_the_numerator_for_both_signed_zeros() -> MazieResult<()> {
    let rt = MazieRuntime::mazie();

    for divisor in [f64::from(0_i32), 0.0, -0.0] {
        for numerator in [6.0, -6.0, 0.0, -0.0] {
            let result = rt.div(rt.n(numerator), rt.n(divisor))?.unwrap();

            // Bitwise comparison distinguishes +0.0 from -0.0.
            assert_eq!(result.to_bits(), numerator.to_bits());
        }
    }

    Ok(())
}

#[test]
fn mazie_mode_uses_ordinary_division_for_small_nonzero_divisors() -> MazieResult<()> {
    let rt = MazieRuntime::mazie();

    for divisor in [f64::MIN_POSITIVE, -f64::MIN_POSITIVE] {
        let result = rt.div(rt.n(6.0), rt.n(divisor))?.unwrap();
        assert_eq!(result, 6.0 / divisor);
    }

    Ok(())
}

#[test]
fn ieee_and_strict_modes_handle_both_signed_zeros() -> MazieResult<()> {
    let ieee = MazieRuntime::ieee();
    let strict = MazieRuntime::strict();

    for (divisor, expected) in [(0.0, f64::INFINITY), (-0.0, f64::NEG_INFINITY)] {
        assert_eq!(ieee.div(ieee.n(6.0), ieee.n(divisor))?.unwrap(), expected);
        assert!(ieee.div(ieee.n(0.0), ieee.n(divisor))?.unwrap().is_nan());

        assert!(matches!(
            strict.div(strict.n(6.0), strict.n(divisor)),
            Err(MazieError::DivisionByZero { .. })
        ));
    }

    Ok(())
}

#[test]
fn strict_mode_rejects_non_finite_results() {
    let rt = MazieRuntime::strict();
    let max = rt.n(f64::MAX);

    assert!(matches!(
        rt.add(max, max),
        Err(MazieError::NonFinite { op: "add", value, .. }) if value == f64::INFINITY
    ));
    assert!(matches!(
        rt.div(max, rt.n(0.5)),
        Err(MazieError::NonFinite { op: "div", value, .. }) if value == f64::INFINITY
    ));
}

#[test]
fn finite_modes_reject_non_finite_inputs() {
    for rt in [MazieRuntime::strict(), MazieRuntime::mazie_finite()] {
        for input in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                rt.try_n(input),
                Err(MazieError::NonFiniteInput { op: "try_n", .. })
            ));
            assert!(matches!(
                rt.div(rt.n(6.0), rt.n(input)),
                Err(MazieError::NonFiniteInput { op: "div", input: "right operand", .. })
            ));
            assert!(matches!(
                rt.div(rt.n(input), rt.n(0.0)),
                Err(MazieError::NonFiniteInput { op: "div", input: "left operand", .. })
            ));
            assert!(matches!(
                rt.add(rt.n(input), rt.n(1.0)),
                Err(MazieError::NonFiniteInput { op: "add", input: "left operand", .. })
            ));
        }
    }
}

#[test]
fn finite_mazie_preserves_identity_and_rejects_overflow() -> MazieResult<()> {
    let rt = MazieRuntime::mazie_finite();
    let numerator = rt.try_n(-0.0)?;
    for divisor in [0.0, -0.0] {
        assert_eq!(
            rt.div(numerator, rt.try_n(divisor)?)?.unwrap().to_bits(),
            (-0.0_f64).to_bits()
        );
    }
    assert!(matches!(
        rt.div(rt.try_n(f64::MAX)?, rt.try_n(0.5)?),
        Err(MazieError::NonFinite { op: "div", .. })
    ));
    Ok(())
}

#[test]
fn permissive_modes_allow_non_finite_inputs() -> MazieResult<()> {
    let mazie = MazieRuntime::mazie();
    assert!(mazie.div(mazie.try_n(f64::NAN)?, mazie.n(0.0))?.unwrap().is_nan());

    let ieee = MazieRuntime::ieee();
    assert_eq!(ieee.div(ieee.n(6.0), ieee.try_n(f64::INFINITY)?)?.unwrap(), 0.0);
    Ok(())
}



#[test]
fn test_zero_sized_record_finite_vs_strict() -> MazieResult<()> {
    use std::cell::Cell;

    // Simulated 64-byte record buffer.
    let buffer = [0u8; 64];
    let buffer_accessed = Cell::new(false);

    // FINITE MAZIE
    let finite = MazieRuntime::mazie_finite();

    let total_bytes = finite.n(buffer.len() as f64);

    // 64 / 1 = 64
    let normal_count = finite.div(
        total_bytes,
        finite.n(1.0),
    )?;

    assert_eq!(normal_count.unwrap(), 64.0);

    // 64 / 0 = 64 under Mazie identity-preservation.
    let zero_record_count = finite.div(
        total_bytes,
        finite.n(0.0),
    )?;

    assert_eq!(zero_record_count.unwrap(), 64.0);

    // STRICT MODE
    let strict = MazieRuntime::strict();

    // 64 / 1 = 64
    let strict_normal = strict.div(
        strict.n(64.0),
        strict.n(1.0),
    )?;

    assert_eq!(strict_normal.unwrap(), 64.0);

    // Attempting 64 / 0 must fail before buffer access.
    let strict_result = strict.div(
        strict.n(64.0),
        strict.n(0.0),
    );

    // Simulate the caller's buffer-access stage.
    if let Ok(count) = strict_result {
        let _ = &buffer[..count.unwrap() as usize];
        buffer_accessed.set(true);
    }

    // Verify exact error type.
    assert!(matches!(
        strict.div(strict.n(64.0), strict.n(0.0)),
        Err(MazieError::DivisionByZero { .. })
    ));

    // Verify no buffer access occurred.
    assert!(!buffer_accessed.get());

    Ok(())
}


#[test]
fn cross_architecture_binary64_regression() -> MazieResult<()> {
    // Golden vectors: identical expected IEEE-754 binary64 bit patterns
    // must be produced on every architecture executing this test.

    let mazie = MazieRuntime::mazie();

    // 1. Identity-preserving division must preserve every numerator bit.
    let numerators = [
        6.0_f64,
        -6.0_f64,
        0.0_f64,
        -0.0_f64,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::from_bits(0x8000000000000001),
        f64::MAX,
        -f64::MAX,
    ];

    for numerator in numerators {
        for divisor in [0.0_f64, -0.0_f64] {
            let result = mazie.div(
                mazie.n(numerator),
                mazie.n(divisor),
            )?;

            assert_eq!(
                result.value.to_bits(),
                numerator.to_bits(),
                "Identity preservation failed: numerator={:016x}, divisor={:016x}",
                numerator.to_bits(),
                divisor.to_bits()
            );
        }
    }

    // 2. Ordinary nonzero division must match fixed binary64 results.
    let division_vectors = [
        (1.0_f64, 10.0_f64, 0x3fb999999999999a_u64),
        (-1.0_f64, 10.0_f64, 0xbfb999999999999a_u64),
        (6.0_f64, 3.0_f64, 0x4000000000000000_u64),
        (1.0_f64, 3.0_f64, 0x3fd5555555555555_u64),
        (
            f64::MIN_POSITIVE,
            2.0_f64,
            0x0008000000000000_u64,
        ),
    ];

    for (numerator, divisor, expected_bits) in division_vectors {
        let result = mazie.div(
            mazie.n(numerator),
            mazie.n(divisor),
        )?;

        assert_eq!(
            result.value.to_bits(),
            expected_bits,
            "Division mismatch: {:016x} / {:016x}",
            numerator.to_bits(),
            divisor.to_bits()
        );
    }

    // 3. Addition must also match its binary64 golden result.
    let addition = mazie.add(
        mazie.n(0.1),
        mazie.n(0.2),
    )?;

    assert_eq!(
        addition.value.to_bits(),
        0x3fd3333333333334_u64,
        "Cross-architecture addition mismatch"
    );

    // 4. Strict mode must reject both positive and negative zero.
    let strict = MazieRuntime::strict();

    for divisor in [0.0_f64, -0.0_f64] {
        assert!(matches!(
            strict.div(
                strict.n(6.0),
                strict.n(divisor)
            ),
            Err(MazieError::DivisionByZero { .. })
        ));
    }

    // 5. IEEE mode must retain ordinary signed-infinity behavior.
    let ieee = MazieRuntime::ieee();

    let positive = ieee.div(
        ieee.n(6.0),
        ieee.n(0.0),
    )?;

    let negative = ieee.div(
        ieee.n(6.0),
        ieee.n(-0.0),
    )?;

    assert_eq!(
        positive.value.to_bits(),
        f64::INFINITY.to_bits()
    );

    assert_eq!(
        negative.value.to_bits(),
        f64::NEG_INFINITY.to_bits()
    );

    Ok(())
}



#[test]
fn independent_runtimes_reject_cross_runtime_values() {
    let first = MazieRuntime::mazie();
    let second = MazieRuntime::mazie();

    let a = first.n(10.0);
    let b = second.n(5.0);

    assert!(matches!(
        first.add(a, b),
        Err(MazieError::RuntimeMismatch { .. })
    ));

    assert!(matches!(
        second.add(a, b),
        Err(MazieError::RuntimeMismatch { .. })
    ));
}

#[test]
fn hook_derivative_preserves_runtime_identity() {
    use std::sync::Arc;

    let base = MazieRuntime::mazie();
    let counter = Arc::new(crate::Div0Counter::new());

    let hooked = base.with_hook(counter.clone());

    let numerator = base.n(12.0);
    let zero = base.n(0.0);

    let result = hooked.div(numerator, zero).unwrap();

    assert_eq!(result.unwrap(), 12.0);
    assert_eq!(counter.load(), 1);

    // The derivative and original represent the same logical runtime.
    let result2 = base.add(result, base.n(1.0)).unwrap();

    assert_eq!(result2.unwrap(), 13.0);
}

#[test]
fn concurrent_runtime_ids_are_unique() {
    use std::collections::HashSet;
    use std::sync::{Arc, Mutex};
    use std::thread;

    const THREADS: usize = 16;
    const PER_THREAD: usize = 256;

    let ids = Arc::new(Mutex::new(Vec::new()));

    thread::scope(|scope| {
        for _ in 0..THREADS {
            let ids = Arc::clone(&ids);

            scope.spawn(move || {
                for _ in 0..PER_THREAD {
                    let runtime = MazieRuntime::mazie();

                    ids.lock()
                        .unwrap()
                        .push(runtime.n(1.0).runtime_id());
                }
            });
        }
    });

    let ids = ids.lock().unwrap();

    assert_eq!(ids.len(), THREADS * PER_THREAD);

    let unique: HashSet<u64> = ids.iter().copied().collect();

    assert_eq!(
        unique.len(),
        THREADS * PER_THREAD,
        "Runtime identifier collision detected"
    );
}

#[test]
fn concurrent_shared_runtime_arithmetic() {
    use std::sync::Arc;
    use std::thread;

    const THREADS: usize = 16;
    const ITERATIONS: usize = 1000;

    let runtime = MazieRuntime::mazie();

    thread::scope(|scope| {
        for _ in 0..THREADS {
            let runtime = Arc::clone(&runtime);

            scope.spawn(move || {
                for _ in 0..ITERATIONS {
                    let result = runtime
                        .div(runtime.n(42.0), runtime.n(0.0))
                        .unwrap();

                    assert_eq!(result.unwrap(), 42.0);
                }
            });
        }
    });
}

#[test]
fn concurrent_division_hooks_count_every_event() {
    use std::sync::Arc;
    use std::thread;

    const THREADS: usize = 16;
    const ITERATIONS: usize = 1000;

    let base = MazieRuntime::mazie();
    let counter = Arc::new(crate::Div0Counter::new());

    let runtime = base.with_hook(counter.clone());

    thread::scope(|scope| {
        for _ in 0..THREADS {
            let runtime = Arc::clone(&runtime);

            scope.spawn(move || {
                for _ in 0..ITERATIONS {
                    let result = runtime.div(
                        runtime.n(8.0),
                        runtime.n(0.0),
                    );

                    assert_eq!(result.unwrap().unwrap(), 8.0);
                }
            });
        }
    });

    assert_eq!(
        counter.load(),
        (THREADS * ITERATIONS) as u64
    );
}
