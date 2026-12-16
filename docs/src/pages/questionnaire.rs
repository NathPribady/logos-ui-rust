use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Questionnaire", "Asks one question at a time: for onboarding, surveys and intake forms that would be daunting as one long page.")
        .components(&["Questionnaire", "Question", "QuestionOption"])
        .demo("intake", "An intake form", "Single choice, multiple choice and a written answer. The last question is optional, so it can be skipped.", intake)
        .usage(&[
            "Keep it short. Past six or seven questions, show a normal form with sections instead.",
            "Mark a question optional rather than adding a “no answer” option.",
            "Answers are kept as you go back and forth, and all of them are sent with the form, each under its question's id.",
        ])
        .a11y(&[
            "Each question is a fieldset whose legend is the question, with native radio buttons or checkboxes inside.",
            "Moving to another question moves focus to it, so it is read out and the keyboard continues from there.",
            "Leaving a required question empty shows an error in text, announced at once.",
            "Progress is given in words (“Question 2 of 3”), not only by the bar.",
        ])
        .keyboard(&[("↑ / ↓", "Moves between the options of a single-choice question"), ("Space", "Chooses the focused option"), ("1 to 9", "Chooses the option with that number, when shortcuts are on"), ("Enter", "Goes to the next question. In a multi-line answer it starts a new line")])
}

fn questions() -> Vec<Question> {
    vec![
        Question::single(
            "purpose",
            "What brings you to the archive?",
            [
                QuestionOption::new("research", "Research").description("For a thesis, a book or an article"),
                QuestionOption::new("family", "Family history"),
                QuestionOption::new("teaching", "Teaching").description("Material for a class or a workshop"),
            ],
        ),
        Question::multiple(
            "material",
            "Which kinds of material do you want to see?",
            [("documents", "Documents and letters"), ("newspapers", "Newspapers and magazines"), ("photographs", "Photographs"), ("recordings", "Sound recordings")],
        )
        .description("Choose all that apply."),
        Question::text("notes", "Anything we should prepare before you arrive?").multiline(true).optional(true).placeholder("Titles, dates, names"),
    ]
}

fn intake() -> Markup {
    // With `.action("/visits")` the finished form posts every answer under its question's id. Without one it only
    // sends `lg:complete`; the page's own script then shows the answers in the callout written below.
    col_with(
        16,
        Some(520),
        (
            Questionnaire::new("Visit request", questions()).submit_label("Send request").shortcuts(true),
            el("template").attr("data-docs-result", true).child(
                el("div")
                    .attr("tabindex", "-1")
                    .class("docs-result")
                    .child(Callout::new(DescriptionList::new([("Purpose", ""), ("Material", ""), ("Notes", "")])).tone(Tone::Success).title("Request received")),
            ),
        ),
    )
    .render()
}
