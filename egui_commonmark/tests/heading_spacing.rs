use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

/// Measure the painted labels relative to the viewer so the test is independent of panel margins.
fn check_spacing(mut render: impl FnMut(&mut egui::Ui, &mut CommonMarkCache)) {
    let ctx = egui::Context::default();
    let mut cache = CommonMarkCache::default();
    let mut top = 0.0;
    let output = ctx.run_ui(Default::default(), |ui| {
        top = ui.next_widget_position().y;
        render(ui, &mut cache);
    });
    let bounds = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing label {label:?}"))
    };

    assert!((bounds("First").top() - top).abs() < 1.0);
    let body = bounds("Body");
    assert!(bounds("Later").top() - body.bottom() >= body.height() - 1.0);
    // Inside a list, ordinary paragraph breaks are suppressed. A heading still needs its own row.
    assert!(bounds("Nested").top() >= bounds("Item").bottom());
}

macro_rules! spacing_test {
    ($name:ident, $source:literal) => {
        #[test]
        fn $name() {
            check_spacing(|ui, cache| {
                CommonMarkViewer::new().show(ui, cache, $source);
            });
            #[cfg(feature = "macros")]
            check_spacing(|ui, cache| {
                egui_commonmark::commonmark!(ui, cache, $source);
            });
        }
    };
}

spacing_test!(
    atx_heading,
    "# First\n\nBody\n\n## Later\n\n- Item\n  ## Nested"
);
spacing_test!(
    setext_heading,
    "\nFirst\n=====\n\nBody\n\n## Later\n\n- Item\n  ## Nested"
);
spacing_test!(
    paragraph,
    "First\n\nBody\n\n## Later\n\n- Item\n  ## Nested"
);
