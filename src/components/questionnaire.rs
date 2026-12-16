use crate::html::{el, num, Markup, Render};
use crate::locale::{fill, t};
use crate::macros::component;

/// One choice of a [`Question`].
#[derive(Clone, Debug)]
pub struct QuestionOption {
    value: String,
    label: Markup,
    description: Markup,
}

impl QuestionOption {
    /// A choice: what is stored as the answer when it is chosen, and its text.
    pub fn new(value: impl Into<String>, label: impl Render) -> Self {
        QuestionOption { value: value.into(), label: label.render(), description: Markup::default() }
    }
    /// A line of explanation under the label.
    pub fn description(mut self, description: impl Render) -> Self {
        self.description = description.render();
        self
    }
}

impl<V: Into<String>, L: Render> From<(V, L)> for QuestionOption {
    /// `(value, label)`.
    fn from((value, label): (V, L)) -> Self {
        QuestionOption::new(value, label)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Single,
    Multiple,
    Text,
}

/// One question of a [`Questionnaire`].
#[derive(Clone, Debug)]
pub struct Question {
    id: String,
    title: Markup,
    description: Markup,
    kind: Kind,
    options: Vec<QuestionOption>,
    optional: bool,
    placeholder: Option<String>,
    multiline: bool,
}

impl Question {
    fn new(id: impl Into<String>, title: impl Render, kind: Kind) -> Self {
        Question { id: id.into(), title: title.render(), description: Markup::default(), kind, options: Vec::new(), optional: false, placeholder: None, multiline: false }
    }
    /// A question with one answer to choose. The id is the answer's field name in the form.
    pub fn single<I>(id: impl Into<String>, title: impl Render, options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<QuestionOption>,
    {
        Question { options: options.into_iter().map(Into::into).collect(), ..Question::new(id, title, Kind::Single) }
    }
    /// A question with any number of answers to choose.
    pub fn multiple<I>(id: impl Into<String>, title: impl Render, options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<QuestionOption>,
    {
        Question { options: options.into_iter().map(Into::into).collect(), ..Question::new(id, title, Kind::Multiple) }
    }
    /// A question with a written answer.
    pub fn text(id: impl Into<String>, title: impl Render) -> Self {
        Question::new(id, title, Kind::Text)
    }
    /// Extra guidance under the title.
    pub fn description(mut self, description: impl Render) -> Self {
        self.description = description.render();
        self
    }
    /// The question may be skipped.
    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }
    /// For written answers: shown while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
    /// For written answers: several lines instead of one.
    pub fn multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }
}

component! {
    /// One question at a time, for onboarding, surveys and intake forms. Needs the script to step through.
    ///
    /// Single choice, multiple choice or a written answer, with progress, Back, Skip for optional questions,
    /// and a check that a required one is answered. Focus moves to each new question, so keyboard and
    /// screen-reader users follow along. It is a real form: every answer is in it under the question's id.
    /// Finishing sends `lg:complete` with the answers, then posts the form if it has an `action`.
    pub struct Questionnaire() {
        /// Names the form for screen readers, for example "Visit request".
        label: String,
        /// The questions, in the order they are asked.
        questions: Vec<Question>,
        /// Where the form posts to when the last question is finished.
        action: Option<String>,
        /// The form's method. Defaults to "post" when there is an `action`.
        method: Option<String>,
        /// The question on screen, starting at 0: for forms your server steps through without the script.
        step: usize = 0,
        /// Text of the last button.
        submit_label: Markup,
        /// Lets the number keys 1 to 9 choose an option, and shows the number beside each.
        shortcuts: bool,
        [answers: Vec<(String, String)> = Vec::new()],
    }
}

impl Questionnaire {
    /// A questionnaire with its name and questions.
    pub fn new(label: impl Into<String>, questions: impl IntoIterator<Item = Question>) -> Self {
        Questionnaire::default().label(label).questions(questions)
    }
    /// An answer to begin with, for example from a saved draft. Call it once per chosen option of a
    /// question with several answers.
    pub fn answer(mut self, id: impl Into<String>, value: impl Into<String>) -> Self {
        self.answers.push((id.into(), value.into()));
        self
    }
}

impl Render for Questionnaire {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let total = self.questions.len();
        if total == 0 {
            return;
        }
        let at = self.step.min(total - 1);
        let id = crate::ids::next();
        let answers = |q: &Question| self.answers.iter().filter(|(key, _)| *key == q.id).map(|(_, value)| value.as_str()).collect::<Vec<_>>();
        let questions = self.questions.iter().enumerate().map(|(i, q)| {
            // The question on screen has the plain ids; the others, kept hidden for the script, have their own.
            let base = if i == at { id.clone() } else { format!("{id}-q{i}") };
            let (title_id, desc_id) = (format!("{base}-title"), format!("{base}-desc"));
            let given = answers(q);
            let field = match q.kind {
                Kind::Text if q.multiline => el("textarea").class("lg-input lg-textarea").attr("name", q.id.as_str()).attr("aria-labelledby", title_id.as_str()).attr("placeholder", q.placeholder.as_deref()).child(given.first().copied().unwrap_or("")),
                Kind::Text => el("input").class("lg-input").attr("name", q.id.as_str()).attr("aria-labelledby", title_id.as_str()).attr("placeholder", q.placeholder.as_deref()).attr("value", given.first().copied().unwrap_or("")),
                _ => el("div").class("lg-questionnaire__options").children(q.options.iter().enumerate().map(|(n, option)| {
                    let checked = given.contains(&option.value.as_str());
                    el("label")
                        .class("lg-questionnaire__option")
                        .flag("data-checked", checked)
                        .child(el("input").class("lg-check__input").attr("type", if q.kind == Kind::Single { "radio" } else { "checkbox" }).attr("name", q.id.as_str()).attr("value", option.value.as_str()).attr("checked", checked))
                        .child(el("span").class("lg-questionnaire__text").child(el("span").child(&option.label)).child((!option.description.is_empty()).then(|| el("span").class("lg-questionnaire__hint").child(&option.description))))
                        .child((self.shortcuts && n < 9).then(|| el("kbd").class("lg-kbd lg-questionnaire__key").attr("aria-hidden", "true").child(n + 1)))
                })),
            };
            el("fieldset")
                .class("lg-questionnaire__question")
                .attr("aria-describedby", (!q.description.is_empty()).then_some(desc_id.as_str()))
                .attr("hidden", i != at)
                .attr("data-lg-kept", i != at)
                .attr("data-lg-optional", q.optional)
                .child(
                    el("legend")
                        .attr("id", title_id.as_str())
                        .attr("tabindex", "-1")
                        .class("lg-questionnaire__title")
                        .child(&q.title)
                        .child(q.optional.then(|| (" ", el("span").class("lg-questionnaire__optional").child(format!("({})", m.optional))))),
                )
                .child((!q.description.is_empty()).then(|| el("p").attr("id", desc_id.as_str()).class("lg-questionnaire__desc").child(&q.description)))
                .child(field)
        });
        let last = at == total - 1;
        let finish = if self.submit_label.is_empty() { m.finish.render() } else { self.submit_label.clone() };
        let any_optional = self.questions.iter().any(|q| q.optional);
        let skip_now = self.questions[at].optional;
        el("form")
            .class("lg-questionnaire")
            .attr("aria-label", self.label.as_str())
            .attr("novalidate", true)
            .attr("action", self.action.as_deref())
            .attr("method", self.method.as_deref().or(self.action.as_ref().map(|_| "post")))
            .attr("data-lg-shortcuts", self.shortcuts)
            .attr("data-lg-id", id.as_str())
            .attrs(&self.attrs)
            .child(
                el("div")
                    .class("lg-questionnaire__progress")
                    .child(el("span").child(fill(m.question_of, &[("n", &(at + 1).to_string()), ("total", &total.to_string())])))
                    .child(el("span").class("lg-questionnaire__bar").attr("aria-hidden", "true").child(el("span").style("width", format!("{}%", num((at + 1) as f64 / total as f64 * 100.0))))),
            )
            .children(questions)
            .child(
                el("div")
                    .class("lg-questionnaire__actions")
                    .child(el("button").attr("type", "button").class("lg-btn").attr("data-variant", "ghost").attr("disabled", at == 0).attr("data-lg-back", true).child(m.back))
                    .child(any_optional.then(|| el("button").attr("type", "button").class("lg-btn").attr("data-variant", "ghost").attr("hidden", !skip_now).attr("data-lg-kept", !skip_now).attr("data-lg-skip", true).child(m.skip)))
                    .child(el("button").attr("type", "submit").class("lg-btn").attr("data-variant", "primary").attr("data-lg-next", m.next).attr("data-lg-finish", finish.as_str()).child(if last { finish.clone() } else { m.next.render() })),
            )
            .render_to(out);
    }
}
