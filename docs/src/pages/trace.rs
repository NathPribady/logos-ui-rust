use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Step log", "A compact list of what a process did, is doing and has still to do: an import, a search, a review.")
        .components(&["Trace", "TraceStep"])
        .demo("steps", "States", "A step is done unless you say it is running, pending or failed.", steps)
        .demo("withdetail", "Steps that open", "Children become detail the reader can open. A log inside a step nests.", with_detail)
        .demo("live", "A process in progress", "", live)
        .usage(&[
            "Use Timeline for things that happened on dates, Stepper for steps the person takes, and the step log for work a system does for them.",
            "Keep titles short and put counts or durations in the description.",
        ])
        .a11y(&[
            "It is an ordered list. Each step's state is also given in words for screen readers, so it never depends on the icon or its colour.",
            "A step with detail is a native disclosure: Enter or Space opens it.",
            "The running step is marked busy.",
        ])
        .keyboard(&[("Enter or Space", "Opens or closes a step that has detail")])
}

fn steps() -> Markup {
    col_with(
        16,
        Some(520),
        Trace::new((
            TraceStep::new("Uploaded 42 scans").description("1.3 GB"),
            TraceStep::new("Read the text on each page").description("3 minutes"),
            TraceStep::new("Matching names and places").status(TraceStatus::Running).description("28 of 42 pages"),
            TraceStep::new("Publish the records").status(TraceStatus::Pending),
        ))
        .label("Import of the cooperative's papers"),
    )
    .render()
}

fn with_detail() -> Markup {
    col_with(
        16,
        Some(520),
        Trace::new((
            TraceStep::new("Searched the archive").description("12 records").open(true).child(
                Trace::new((TraceStep::new("“market women cooperative 1957”").description("9 records"), TraceStep::new("“koperasi wanita pasar Semarang”").description("3 records"))).label("Searches"),
            ),
            TraceStep::new("Read three documents").child(Text::new("Annual report 1957, minutes of the March meeting, and a newspaper notice. All sample content.").size(TextSize::Sm)),
            TraceStep::new("Open the membership ledger").status(TraceStatus::Failed).description("No permission").child(Text::new("The ledger is restricted to members. Sign in to include it.").size(TextSize::Sm)),
        ))
        .label("How the answer was found"),
    )
    .render()
}

fn live() -> Markup {
    // A trace is plain markup: when a step finishes, your server writes the list again, or your script swaps the
    // step. Here the page's own script does the swapping, with steps this page wrote into a <template>.
    let stages = ["Check the files", "Read the text", "Match names and places", "Publish"];
    let status = |i: usize, at: usize| if i < at { TraceStatus::Done } else if i == at { TraceStatus::Running } else { TraceStatus::Pending };
    col_with(
        16,
        Some(520),
        (
            Trace::new(fragment(stages.iter().enumerate().map(|(i, title)| TraceStep::new(*title).status(status(i, 1))))).label("Import steps").attr("data-docs-live", "1"),
            row((
                Button::new("Finish this step").variant(ButtonVariant::Outline).size(ButtonSize::Sm).attr("data-docs-live-step", "next"),
                Button::new("Start again").variant(ButtonVariant::Ghost).size(ButtonSize::Sm).attr("data-docs-live-step", "reset"),
            )),
            el("template").attr("data-docs-live-marks", true).child(fragment([TraceStatus::Done, TraceStatus::Running, TraceStatus::Pending].map(|s| TraceStep::new("").status(s)))),
        ),
    )
    .render()
}
