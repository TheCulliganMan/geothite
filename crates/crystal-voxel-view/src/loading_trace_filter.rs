//! Narrow native diagnostics without forcing the detailed render graph barriers.
#[cfg(not(target_arch = "wasm32"))]
fn parse_prefixes(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}
#[cfg(not(target_arch = "wasm32"))]
fn prefixes() -> &'static [String] {
    static PREFIXES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    PREFIXES.get_or_init(|| {
        std::env::var("CRYSTAL_LOADING_TRACE_PREFIX")
            .ok()
            .as_deref()
            .map(parse_prefixes)
            .unwrap_or_default()
    })
}
#[cfg(not(target_arch = "wasm32"))]
fn matches_prefixes(name: &str, prefixes: &[String]) -> bool {
    prefixes.is_empty() || prefixes.iter().any(|prefix| name.starts_with(prefix))
}

pub(super) fn allows(name: &str) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        matches_prefixes(name, prefixes())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        true
    }
}

pub(super) fn full_graph() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        prefixes().is_empty()
    }
    #[cfg(target_arch = "wasm32")]
    {
        true
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn independent_trace_prefixes_do_not_enable_unrequested_graph_spans() {
        let selected =
            parse_prefixes(" frame., region. ,world.,presentation.frame,render.frame,, ");
        assert_eq!(selected.len(), 5);
        for name in [
            "frame.main",
            "region.sync_terrain",
            "world.window_promote",
            "presentation.frame",
            "render.frame",
        ] {
            assert!(matches_prefixes(name, &selected));
        }
        assert!(!matches_prefixes("render.graph.node", &selected));
        assert!(!matches_prefixes("unrelated.trace", &selected));
        assert!(matches_prefixes(
            "render.graph.node",
            &parse_prefixes(" , ,")
        ));
        assert!(matches_prefixes(
            "region.sync_terrain",
            &parse_prefixes("region.")
        ));
        assert!(!matches_prefixes("frame.main", &parse_prefixes("region.")));
    }
}
