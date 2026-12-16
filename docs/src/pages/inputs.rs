use crate::site::*;
use logosid_ui::locale;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Search, password, number, code", "Four inputs with a job: a search box that clears, a password you can check, a number with steppers, and a one-time code.")
        .components(&["SearchInput", "PasswordInput", "NumberInput", "InputOTP"])
        .demo("search", "Search input", "Escape or the clear button empties it. Put it in a form with role search.", search)
        .demo("password", "Password input", "", password)
        .demo("numbers", "Number input", "Type, or step with the buttons and arrow keys. `prefix`, `suffix` and `grouped` change how the value is shown when the field is not being edited.", numbers)
        .demo("onetimecode", "One-time code", "A single real input sits behind the boxes, so pasting, SMS autofill and screen readers behave as with any text field.", one_time_code)
        .a11y(&[
            "PasswordInput lets people reveal what they typed and never blocks paste or password managers (WCAG 3.3.8).",
            "NumberInput is a spinbutton: the value, minimum and maximum are exposed, and the − and + buttons are extra pointer targets outside the tab order.",
            "InputOTP sets autocomplete to one-time-code and uses the numeric keypad on phones.",
        ])
        .keyboard(&[("Escape", "Clears a search input"), ("↑ / ↓", "Steps a number input"), ("Page Up / Page Down", "Steps a number input by ten steps"), ("Home / End", "Jumps to the minimum or maximum")])
}

const RUPIAH: locale::Locale = locale::Locale { decimal: ",", group: ".", ..locale::EN_GB };

fn search() -> Markup {
    col_with(
        16,
        Some(420),
        (
            // A search form is an ordinary form: Enter sends it. Here the page's own script shows the query instead.
            el("form").attr("role", "search").attr("data-docs-search", true).child(SearchInput::new().aria_label("Search the catalogue").placeholder("Search the catalogue").end_slot(Kbd::new("/"))),
            SearchInput::new().size(ControlSize::Lg).aria_label("Search, large").placeholder("Title, person or place").loading(true),
            Text::new("Type and press Enter.").size(TextSize::Sm).tone(TextTone::Muted),
        ),
    )
    .render()
}

fn password() -> Markup {
    col_with(16, Some(420), Field::new("Password", PasswordInput::new().autocomplete("new-password").attr("minlength", "12")).hint("At least 12 characters.")).render()
}

fn numbers() -> Markup {
    col_with(
        16,
        Some(260),
        (
            Field::new("Copies", NumberInput::new().value(1).min(1).max(20)),
            // Thousands are grouped the way the locale in effect writes them; this field uses Indonesian separators.
            locale::with(&RUPIAH, || Field::new("Donation", NumberInput::new().value(50000).min(10000).step(10000.0).prefix("Rp ").grouped(true)).hint("Steps of Rp 10,000.").render()),
        ),
    )
    .render()
}

fn one_time_code() -> Markup {
    col((
        Field::new("Verification code", InputOTP::new().group_size(3)).hint("We sent six digits to your phone."),
        // The field sends `lg:complete` when every slot is filled; the page's own script prints the code here.
        Text::new("Try typing or pasting 123456.").size(TextSize::Sm).tone(TextTone::Muted).attr("role", "status"),
    ))
    .render()
}
