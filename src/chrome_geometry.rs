#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ChromeHoverBands {
    pub(super) top_edge: bool,
    pub(super) toolbar: bool,
    pub(super) side_edge: bool,
    pub(super) sidebar: bool,
}

/// Classify the pointer position for the auto-hiding toolbar and sidebar.
///
/// The sidebar wins over the toolbar band whenever the pointer is actually
/// over it. In minimal-chrome mode a revealed sidebar starts at y=0, so its
/// header sits inside the toolbar band; treating that as "toolbar" makes the
/// toolbar push the sidebar down, which re-targets the pointer and loops.
#[allow(clippy::too_many_arguments)]
pub(super) fn chrome_hover_bands(
    px: i32,
    py: i32,
    win_w: i32,
    toolbar_height: i32,
    sidebar_width: i32,
    sidebar_top: i32,
    sidebar_visible: bool,
    sidebar_on_right: bool,
    edge: i32,
) -> ChromeHoverBands {
    let sb_w = sidebar_width.max(1);
    let sb_top = sidebar_top.max(0);
    let over_sidebar_x = if sidebar_on_right {
        px >= win_w - sb_w
    } else {
        px <= sb_w
    };
    let sidebar = sidebar_visible && py >= sb_top && over_sidebar_x;
    let top_edge = py <= edge && !sidebar;
    let toolbar = py <= toolbar_height && !sidebar;
    let side_edge = !sidebar
        && if sidebar_on_right {
            px >= win_w - edge
        } else {
            px <= edge
        };
    ChromeHoverBands {
        top_edge,
        toolbar,
        side_edge,
        sidebar,
    }
}

#[cfg(test)]
mod hover_band_tests {
    use super::*;

    #[test]
    fn revealed_sidebar_header_takes_priority_over_toolbar() {
        // Minimal chrome: toolbar hidden, sidebar revealed from the left edge.
        let bands = chrome_hover_bands(70, 20, 1440, 48, 180, 0, true, false, 6);
        assert!(bands.sidebar);
        assert!(!bands.toolbar);
        assert!(!bands.top_edge);
        assert!(!bands.side_edge);
    }

    #[test]
    fn toolbar_band_still_works_outside_the_sidebar() {
        let bands = chrome_hover_bands(700, 20, 1440, 48, 180, 0, true, false, 6);
        assert!(!bands.sidebar);
        assert!(bands.toolbar);
        assert!(!bands.top_edge);
    }

    #[test]
    fn visible_toolbar_pushes_the_sidebar_down() {
        // Pointer in the toolbar band is not over a sidebar starting below it.
        let bands = chrome_hover_bands(70, 20, 1440, 48, 180, 48, true, false, 6);
        assert!(!bands.sidebar);
        assert!(bands.toolbar);

        let bands = chrome_hover_bands(70, 60, 1440, 48, 180, 48, true, false, 6);
        assert!(bands.sidebar);
        assert!(!bands.toolbar);
    }

    #[test]
    fn hidden_sidebar_leaves_the_edge_sensors_reachable() {
        let bands = chrome_hover_bands(4, 300, 1440, 48, 180, 0, false, false, 6);
        assert!(!bands.sidebar);
        assert!(bands.side_edge);
        assert!(!bands.toolbar);

        let bands = chrome_hover_bands(700, 2, 1440, 48, 180, 0, false, false, 6);
        assert!(!bands.sidebar);
        assert!(bands.top_edge);
    }

    #[test]
    fn right_side_sidebar_is_mirrored() {
        let bands = chrome_hover_bands(1380, 20, 1440, 48, 180, 0, true, true, 6);
        assert!(bands.sidebar);
        assert!(!bands.toolbar);
        assert!(!bands.side_edge);

        let bands = chrome_hover_bands(60, 300, 1440, 48, 180, 0, false, true, 6);
        assert!(!bands.sidebar);
        assert!(!bands.side_edge);
        let bands = chrome_hover_bands(1438, 300, 1440, 48, 180, 0, false, true, 6);
        assert!(bands.side_edge);
    }
}
