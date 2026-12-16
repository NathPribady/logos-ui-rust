use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Timeline and stepper", "A timeline tells what happened, in order. A stepper shows where someone is in a short process.")
        .components(&["Timeline", "TimelineItem", "Stepper", "Step"])
        .demo("chronology", "Timeline", "", chronology)
        .demo("compact", "Compact timeline", "", compact)
        .demo("steps", "Stepper", "Completed steps can be made clickable to go back. On phones the horizontal stepper stacks.", steps)
        .demo("verticalsteps", "Vertical stepper", "", vertical_steps)
        .a11y(&[
            "Both are ordered lists, so the number of entries and the order are announced.",
            "Dates are <time> elements; give `date_time` for a machine-readable value.",
            "The stepper marks the current step with aria-current and says “completed” for finished ones; state is shown by a check mark and weight as well as colour.",
        ])
}

fn chronology() -> Markup {
    col_with(
        16,
        Some(560),
        Timeline::new((
            TimelineItem::new("Workers at two presses vote to strike").time("12 March 1961").date_time("1961-03-12").tone(TimelineTone::Primary).child("The vote follows three months of talks over night-shift pay."),
            TimelineItem::new("Four dailies fail to appear").time("15 March 1961").date_time("1961-03-15").child("Typesetters at the remaining presses refuse to handle transferred work."),
            TimelineItem::new("Agreement signed").time("2 April 1961").date_time("1961-04-02").tone(TimelineTone::Success).icon(Icon::CHECK.size(16)).child("Night work is paid at time and a half. Printing resumes the next morning."),
        )),
    )
    .render()
}

fn compact() -> Markup {
    Timeline::new((
        TimelineItem::new("Collection founded").time("1952"),
        TimelineItem::new("First catalogue printed").time("1964"),
        TimelineItem::new("Reading room opens to the public").time("1998"),
        TimelineItem::new("Digitisation begins").time("2019"),
    ))
    .density(TimelineDensity::Compact)
    .render()
}

fn steps() -> Markup {
    // On a server each step is usually its own page: give the stepper `.href("/donate?step={step}")` and render it
    // with the step the visitor is on. Here everything stays on one page, so completed steps are buttons and the
    // page's own script calls LogosUI.setStep(stepper, index).
    col((
        Stepper::new("Donation progress", [Step::new("Amount"), Step::new("Your details").description("Name and email"), Step::new("Payment"), Step::new("Done")]).current(1).clickable(true).attr("data-docs-step", "1"),
        row((
            Button::new("Back").variant(ButtonVariant::Outline).size(ButtonSize::Sm).attr("data-docs-step", "-1"),
            Button::new("Continue").size(ButtonSize::Sm).attr("data-docs-step", "1"),
        )),
    ))
    .render()
}

fn vertical_steps() -> Markup {
    Stepper::new(
        "Request status",
        [Step::new("Request received").description("3 June"), Step::new("Items located").description("4 June"), Step::new("Scanning").description("In progress"), Step::new("Ready to download")],
    )
    .orientation(Orientation::Vertical)
    .current(2)
    .render()
}
