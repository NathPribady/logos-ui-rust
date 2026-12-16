use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Colours", "The palette as CSS variables, for both themes. Switch the theme in the header to see the dark values; contrast ratios are measured live from the page.")
        .demo("surfaces", "Surfaces and borders", "Surfaces are flat. --lg-border-control is the darker border used on form controls, which must reach 3 to 1.", surfaces)
        .demo("textcolours", "Text", "Each text colour with its contrast against the page background. Body text needs 4.5 to 1.", text_colours)
        .demo("brand", "Brand", "--lg-brand is the Logos pink for marks and large shapes; --lg-primary is the darker tone that passes contrast as text and as a button fill.", brand)
        .demo("status", "Status", "Reserved for meaning: success, warning, danger, information. Always pair them with text or an icon.", status)
        .demo("chartcolours", "Chart series", "Six categorical colours in a fixed order, chosen to stay apart for colour-blind readers and to reach 3 to 1 on the surface. A seventh series folds into the neutral.", chart_colours)
        .demo("sequential", "Sequential ramp", "One hue from light to dark, for magnitudes on maps and heatmaps.", sequential)
}

/// A row of swatches. With `on`, the page's own script measures each colour's contrast against that token
/// and prints it, again whenever the theme changes.
fn group(tokens: &[&str], on: Option<&str>) -> Markup {
    el("div")
        .class("swatches")
        .children(tokens.iter().map(|token| el("div").class("swatch").attr("data-docs-on", on).child(el("div").class("swatch__chip").attr("style", format!("background:var({token})"))).child(el("span").class("swatch__name").child(*token))))
        .render()
}

fn surfaces() -> Markup {
    group(&["--lg-bg", "--lg-bg-alt", "--lg-bg-hover", "--lg-bg-active", "--lg-bg-elevated", "--lg-bg-inverse", "--lg-border", "--lg-border-strong", "--lg-border-control"], None)
}

fn text_colours() -> Markup {
    group(&["--lg-fg", "--lg-fg-2", "--lg-fg-muted", "--lg-fg-subtle", "--lg-primary", "--lg-success-fg", "--lg-warning-fg", "--lg-danger-fg", "--lg-info-fg"], Some("--lg-bg"))
}

fn brand() -> Markup {
    group(&["--lg-brand", "--lg-primary", "--lg-primary-hover", "--lg-primary-active", "--lg-primary-soft", "--lg-primary-soft-hover", "--lg-primary-border", "--lg-highlight"], None)
}

fn status() -> Markup {
    group(&["--lg-success", "--lg-success-soft", "--lg-warning", "--lg-warning-soft", "--lg-danger", "--lg-danger-soft", "--lg-info", "--lg-info-soft"], None)
}

fn chart_colours() -> Markup {
    group(&["--lg-chart-1", "--lg-chart-2", "--lg-chart-3", "--lg-chart-4", "--lg-chart-5", "--lg-chart-6", "--lg-chart-muted"], Some("--lg-bg"))
}

fn sequential() -> Markup {
    group(&["--lg-seq-1", "--lg-seq-2", "--lg-seq-3", "--lg-seq-4", "--lg-seq-5", "--lg-seq-6"], None)
}
