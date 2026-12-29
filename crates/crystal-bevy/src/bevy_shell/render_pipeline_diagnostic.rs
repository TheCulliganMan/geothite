//! Explicit disposable Windows walking diagnostic, never a shipping policy change.
pub(super) fn async_walk_policy(
    request: Option<&str>,
    disposable_walk: bool,
    trace: bool,
    inventory: bool,
) -> Result<bool, &'static str> {
    match request {
        None | Some("0") => Ok(false),
        Some("1") if disposable_walk && trace && inventory => Ok(true),
        Some("1") => Err(
            "async walking diagnostic requires ordinary fresh native walk capture or synthetic no-readback measurement, local loading trace and pipeline inventory",
        ),
        _ => Err("CRYSTAL_RENDER_TEST_ASYNC_WALK_PIPELINES must be 0 or 1"),
    }
}
/// Capture keeps its existing admission. The explicit measurement variant is
/// permitted only with synthetic ordinary input, no screen/record readback,
/// and all the same fresh session, local trace and inventory checks.
pub(super) fn disposable_walk_output(
    screenshot: bool, record: bool, measure: bool, synthetic: bool,
) -> bool {
    if measure {
        synthetic && !screenshot && !record
    } else {
        screenshot || record
    }
}

// Reject a trace filter that silently excludes either readiness inventory.
pub(super) fn inventory_trace_selected(prefix: Option<&str>) -> bool {
    let parts: Vec<_> = prefix
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    parts.is_empty()
        || [
            "render.pipeline_inventory_before",
            "render.pipeline_inventory_after",
        ]
        .iter()
        .all(|name| parts.iter().any(|part| name.starts_with(part)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shipping_async_measure_requires_explicit_synthetic_disposable_no_readback() {
        let valid = disposable_walk_output(false, false, true, true);
        assert!(valid);
        assert_eq!(async_walk_policy(None, valid, true, true), Ok(false));
        assert_eq!(async_walk_policy(Some("0"), valid, true, true), Ok(false));
        assert_eq!(async_walk_policy(Some("1"), valid, true, true), Ok(true));
        for invalid in [
            disposable_walk_output(false, false, true, false),
            disposable_walk_output(true, false, true, true),
            disposable_walk_output(false, true, true, true),
            disposable_walk_output(false, false, false, true),
        ] {
            assert!(!invalid);
            assert!(async_walk_policy(Some("1"), invalid, true, true).is_err());
        }
        assert!(disposable_walk_output(true, false, false, false));
        assert!(disposable_walk_output(false, true, false, false));
        assert!(disposable_walk_output(true, true, false, true));
        assert!(async_walk_policy(Some("1"), valid, false, true).is_err());
        assert!(async_walk_policy(Some("1"), valid, true, false).is_err());
    }

    #[test]
    fn shipping_async_probe_never_changes_default_strict_screenshot_policy() {
        assert_eq!(async_walk_policy(None, true, true, true), Ok(false));
        assert_eq!(async_walk_policy(Some("0"), true, true, true), Ok(false));
        assert_eq!(async_walk_policy(Some("1"), true, true, true), Ok(true));
        for (fresh, trace, inventory) in [
            (false, true, true),
            (true, false, true),
            (true, true, false),
        ] {
            assert!(async_walk_policy(Some("1"), fresh, trace, inventory).is_err());
        }
        assert!(async_walk_policy(Some("yes"), true, true, true).is_err());
        assert!(inventory_trace_selected(None));
        assert!(inventory_trace_selected(Some("frame.,render.")));
        assert!(!inventory_trace_selected(Some(
            "frame.,render.pipeline_inventory_before"
        )));
        assert!(!inventory_trace_selected(Some("frame.")));
    }
}
