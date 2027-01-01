//! Pointer validation and caller-owned details for f64 batch calls.
use super::{Fault, RmOrbitErrorDetail, finish, mapped_fault, nonnull};
use ricemath_orbit::batch::BatchError;

pub(crate) fn count(n: u64, position: i32, field: &'static str) -> Result<usize, Fault> {
    usize::try_from(n)
        .ok()
        .filter(|&n| n <= usize::try_from(isize::MAX).unwrap_or(0) / size_of::<f64>())
        .ok_or(Fault {
            code: super::RM_ORBIT_INVALID_INPUT + 256 * (position + 1),
            field,
            reason: "length exceeds the addressable buffer size",
        })
}

// The export guarantees aligned, readable, live storage; empty buffers may be null.
pub(crate) unsafe fn input<'a>(p: *const f64, n: usize) -> &'a [f64] {
    if n == 0 {
        &[]
    } else {
        // SAFETY: the export's caller guarantees n readable aligned doubles.
        unsafe { core::slice::from_raw_parts(p, n) }
    }
}

// The export guarantees exclusive aligned storage, disjoint from all inputs and detail.
pub(crate) unsafe fn output<'a>(p: *mut f64, n: usize) -> &'a mut [f64] {
    if n == 0 {
        &mut []
    } else {
        // SAFETY: the export's caller guarantees n exclusively writable aligned doubles.
        unsafe { core::slice::from_raw_parts_mut(p, n) }
    }
}

pub(crate) fn pointer(
    p: *const f64,
    n: u64,
    position: i32,
    field: &'static str,
) -> Result<(), Fault> {
    if n == 0 {
        Ok(())
    } else {
        nonnull(p, position, field)
    }
}

pub(crate) fn run(
    detail: *mut RmOrbitErrorDetail,
    names: &[(&str, i32)],
    call: impl FnOnce() -> Result<Result<(), BatchError>, Fault>,
) -> i32 {
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or(Err(Fault {
            code: super::RM_ORBIT_PANIC,
            field: "",
            reason: "the library had an internal error",
        }));
    #[cfg(not(feature = "std"))]
    let result = call();
    let mut local = Fault {
        code: 0,
        field: "",
        reason: "",
    }
    .detail();
    let mut batch = None;
    let result = result.and_then(|result| {
        result.map_err(|error| {
            batch = Some(error);
            match error {
                BatchError::Element { error, .. } => mapped_fault(&error, names),
                BatchError::Length { name, .. } => mapped_fault(
                    &ricemath_orbit::Error::InvalidInput {
                        name,
                        reason: "column length differs from output length",
                    },
                    names,
                ),
            }
        })
    });
    let code = finish(result, &raw mut local);
    match batch {
        Some(BatchError::Element { index, .. }) => {
            local.index = u64::try_from(index).unwrap_or(u64::MAX);
            local.set = super::RM_ORBIT_DETAIL_INDEX;
        }
        Some(BatchError::Length {
            expected, found, ..
        }) => {
            local.expected = u64::try_from(expected).unwrap_or(u64::MAX);
            local.found = u64::try_from(found).unwrap_or(u64::MAX);
            local.set = super::RM_ORBIT_DETAIL_EXPECTED | super::RM_ORBIT_DETAIL_FOUND;
        }
        None => {}
    }
    if !detail.is_null() {
        // SAFETY: the export guarantees one aligned disjoint writable detail struct or null.
        unsafe { detail.write(local) };
    }
    code
}
