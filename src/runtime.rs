
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

use crate::{
    error::{MazieError, MazieResult},
    hook::MazieHook,
    mode::{Div0Policy, MazieMode, NonFinitePolicy},
    num::MazieNum,
};

static NEXT_RUNTIME_ID: AtomicU64 = AtomicU64::new(1);

/// Allocate a runtime identifier without ever allowing counter wraparound.
///
/// Relaxed ordering is sufficient because this counter only guarantees
/// uniqueness. It does not publish or synchronize other data.
fn allocate_runtime_id() -> u64 {
    NEXT_RUNTIME_ID
        .fetch_update(
            Ordering::Relaxed,
            Ordering::Relaxed,
            |current| current.checked_add(1),
        )
        .expect("Mazie runtime identifier space exhausted")
}

pub struct MazieRuntime {
    id: u64,
    pub name: &'static str,
    pub mode: MazieMode,
    hook: Option<Arc<dyn MazieHook>>,
}

impl MazieRuntime {
    pub fn new(name: &'static str, mode: MazieMode) -> Arc<Self> {
        Arc::new(Self {
            id: allocate_runtime_id(),
            name,
            mode,
            hook: None,
        })
    }

    pub fn mazie() -> Arc<Self> {
        Self::new("MazieRuntime::mazie", MazieMode::default())
    }

    /// Identity-preserving division with finite-value validation.
    pub fn mazie_finite() -> Arc<Self> {
        Self::new(
            "MazieRuntime::mazie_finite",
            MazieMode {
                div0: Div0Policy::Identity,
                non_finite: NonFinitePolicy::Error,
            },
        )
    }

    pub fn strict() -> Arc<Self> {
        Self::new(
            "MazieRuntime::strict",
            MazieMode {
                div0: Div0Policy::Error,
                non_finite: NonFinitePolicy::Error,
            },
        )
    }

    pub fn ieee() -> Arc<Self> {
        Self::new(
            "MazieRuntime::ieee",
            MazieMode {
                div0: Div0Policy::Ieee,
                non_finite: NonFinitePolicy::Allow,
            },
        )
    }

    /// Attach an observational hook to the same logical runtime.
    ///
    /// Existing MazieNum values remain valid because the arithmetic
    /// identity and numerical policy have not changed.
    pub fn with_hook(
        self: &Arc<Self>,
        hook: Arc<dyn MazieHook>,
    ) -> Arc<Self> {
        Arc::new(Self {
            id: self.id,
            name: self.name,
            mode: self.mode,
            hook: Some(hook),
        })
    }

    pub fn n(self: &Arc<Self>, value: f64) -> MazieNum {
        MazieNum {
            value,
            runtime_id: self.id,
        }
    }

    pub fn try_n(self: &Arc<Self>, value: f64) -> MazieResult<MazieNum> {
        self.check_input(value, "try_n", "value")?;
        Ok(self.n(value))
    }

    fn check_input(
        &self,
        value: f64,
        op: &'static str,
        input: &'static str,
    ) -> MazieResult<()> {
        if self.mode.non_finite == NonFinitePolicy::Error
            && !value.is_finite()
        {
            return Err(MazieError::NonFiniteInput {
                runtime: self.name,
                op,
                input,
                value,
            });
        }

        Ok(())
    }

    fn ensure(
        &self,
        a: MazieNum,
        b: MazieNum,
        op: &'static str,
    ) -> MazieResult<()> {
        if a.runtime_id != self.id || b.runtime_id != self.id {
            return Err(MazieError::RuntimeMismatch {
                lhs_runtime: a.runtime_id,
                rhs_runtime: b.runtime_id,
                op,
            });
        }

        self.check_input(a.value, op, "left operand")?;
        self.check_input(b.value, op, "right operand")
    }

    fn result(
        &self,
        value: f64,
        op: &'static str,
    ) -> MazieResult<MazieNum> {
        if self.mode.non_finite == NonFinitePolicy::Error
            && !value.is_finite()
        {
            return Err(MazieError::NonFinite {
                runtime: self.name,
                op,
                value,
            });
        }

        Ok(MazieNum {
            value,
            runtime_id: self.id,
        })
    }

    pub fn add(
        &self,
        a: MazieNum,
        b: MazieNum,
    ) -> MazieResult<MazieNum> {
        self.ensure(a, b, "add")?;
        self.result(a.value + b.value, "add")
    }

    pub fn div(
        &self,
        a: MazieNum,
        b: MazieNum,
    ) -> MazieResult<MazieNum> {
        self.ensure(a, b, "div")?;

        if b.value == 0.0 {
            if let Some(hook) = &self.hook {
                hook.on_div0(self.name, a.value, b.value);
            }

            return match self.mode.div0 {
                Div0Policy::Identity => {
                    self.result(a.value, "div")
                }

                Div0Policy::Error => {
                    Err(MazieError::DivisionByZero {
                        runtime: self.name,
                        dividend: a.value,
                        divisor: b.value,
                    })
                }

                Div0Policy::Ieee => {
                    self.result(a.value / b.value, "div")
                }
            };
        }

        self.result(a.value / b.value, "div")
    }
}
