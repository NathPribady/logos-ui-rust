use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Progress and loading", "Progress shows how far a task has come. A meter shows a level within a range. Spinners and skeletons hold the place of content that is on its way.")
        .components(&["Progress", "ProgressRing", "Meter", "Spinner", "Skeleton"])
        .demo("bars", "Progress bar", "Leave `value` out when the duration is unknown.", bars)
        .demo("rings", "Progress ring", "", rings)
        .demo("meters", "Meter", "A measurement, not a task: storage used, a fundraising goal, seats taken.", meters)
        .demo("loading", "Spinner and skeleton", "Use a skeleton when you know the shape of what is loading; a spinner when you do not.", loading)
        .a11y(&[
            "Progress has role progressbar with its value; Meter has role meter with a text value such as “64 of 100 GB”.",
            "A Spinner with a label is announced; without one it is decorative, for use beside visible “Loading” text.",
            "Skeletons are hidden from assistive technology. Set aria-busy on the region that is loading.",
            "The spinner keeps turning under reduced motion, because it carries meaning; the skeleton's shimmer stops.",
        ])
}

fn bars() -> Markup {
    col_with(
        16,
        Some(420),
        (
            Progress::new().value(35).label("Uploading scans"),
            Progress::new().label("Preparing the download"),
            // The page's own script calls LogosUI.setProgress(bar, value) when this is pressed.
            row(Button::new("Advance").size(ButtonSize::Sm).variant(ButtonVariant::Outline).attr("data-docs-advance", true)),
        ),
    )
    .render()
}

fn rings() -> Markup {
    row_with(
        "center",
        20,
        (
            ProgressRing::new().value(72).label("Digitised"),
            ProgressRing::new().value(72).size(72).thickness(6).label("Digitised").child("72%"),
            ProgressRing::new().size(32).label("Loading"),
        ),
    )
    .render()
}

fn meters() -> Markup {
    col_with(
        16,
        Some(420),
        (
            Meter::new("Storage used", 64).value_label("64 of 100 GB"),
            Meter::new("Monthly goal", 8.2).max(10).tone(MeterTone::Success).value_label("Rp 8.2 of 10 million"),
            Meter::new("Seats taken today", 19).max(20).tone(MeterTone::Warning).value_label("19 of 20").size(MeterSize::Sm),
        ),
    )
    .render()
}

fn loading() -> Markup {
    row_with(
        "flex-start",
        24,
        (
            row((Spinner::new().size(SpinnerSize::Sm), Spinner::new(), Spinner::new().size(SpinnerSize::Lg).label("Loading records"))),
            el("div").attr("style", "display:flex;gap:12px;flex:1 1 240px;max-width:360px").child((
                Skeleton::new().shape(SkeletonShape::Circle).width(40).height(40),
                el("div").attr("style", "flex:1;display:grid;gap:8px").child((Skeleton::new().shape(SkeletonShape::Text).width("70%"), Skeleton::new().shape(SkeletonShape::Text), Skeleton::new().shape(SkeletonShape::Text).width("40%"))),
            )),
        ),
    )
    .render()
}
