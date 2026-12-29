use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Script and events", "What the script does without being asked, the events components send, and the few functions for your own code.").body(body)
}

fn events() -> Table {
    // (event, sent by, detail)
    let rows: &[(&str, &str, &str)] = &[
        ("lg:change", "Toggle", "{ pressed }"),
        ("", "SegmentedControl, Tabs, a radio group in a Menu", "{ value }"),
        ("", "ToggleGroup, MultiSelect, FacetList, Accordion", "{ value: [..] }"),
        ("", "Select, Combobox", "{ value }, null when cleared"),
        ("", "NumberInput, Rating", "{ value }"),
        ("", "FileUpload", "{ files }"),
        ("", "DatePicker, Calendar", "{ value }, a date as YYYY-MM-DD"),
        ("", "DateRangePicker, RangeCalendar", "{ from, to }"),
        ("", "RangeSlider", "{ value: [from, to] }"),
        ("", "Chip that can be selected", "{ selected }"),
        ("", "A checkbox item in a Menu", "{ checked }"),
        ("", "Carousel, the image viewer", "{ index }"),
        ("lg:input", "Combobox, Command", "{ text }"),
        ("lg:submit", "Combobox that keeps what was typed", "{ text }"),
        ("", "MessageInput", "{ value }; can be cancelled"),
        ("lg:select", "An item of a Command or a Menu", "{ id, label } for a command"),
        ("", "Tree, GeoMap", "{ id }"),
        ("", "A Map marker without a popup", "{ id, label, index }"),
        ("", "DataTable", "{ ids } of the selected rows"),
        ("lg:open, lg:close", "Dialog, Sheet, Drawer, Popover, Menu", ""),
        ("lg:confirm", "AlertDialog", "can be cancelled, to close it yourself"),
        ("lg:dismiss", "Alert, Banner", "can be cancelled"),
        ("lg:remove", "Chip", "can be cancelled"),
        ("", "Attachment", "{ name }; can be cancelled"),
        ("lg:toggle", "Collapsible, ShowMore", "{ open }"),
        ("", "Tree", "{ id, open }"),
        ("", "ChartFrame, BarChart, LineChart", "{ table }"),
        ("lg:sort", "A sortable heading of a Table", "{ index, sort, next }"),
        ("", "DataTable", "{ key, direction }"),
        ("lg:page", "Pagination, DataTable", "{ page }"),
        ("lg:size, lg:query", "DataTable", "{ size }, { query }"),
        ("lg:action", "DataTable, for a bulk action", "{ ids, action }"),
        ("", "Toast, when its action is pressed", ""),
        ("lg:step", "Stepper with steps that can be pressed", "{ index }"),
        ("lg:copied", "CopyButton, CodeBlock, Snippet", "{ text }"),
        ("lg:complete", "InputOTP", "{ value }"),
        ("", "Questionnaire", "{ answers }; can be cancelled"),
        ("lg:month", "Calendar", "{ month }"),
        ("lg:cursor", "BarChart, LineChart", "{ index }"),
        ("lg:view", "Map", "{ center, zoom, bounds }"),
        ("lg:click", "Map", "{ position }"),
        ("lg:point, lg:bubble, lg:area", "MapPoints, MapBubbles, MapAreas", "{ index, label, position, layer }, { index, label, value, layer }, { index, label, layer }"),
        ("lg:play", "VideoEmbed", ""),
        ("lg:resize", "Resizable", "{ size }"),
        ("lg:clear", "FacetGroup", ""),
        ("lg:theme", "The page, on its root element", "{ theme, resolved }"),
    ];
    Table::new((
        THead::new(TR::new((TH::new("Event"), TH::new("Sent by"), TH::new("detail")))),
        // A row without a name of its own continues the event above it.
        TBody::new(fragment(rows.iter().enumerate().map(|(at, (_, by, detail))| {
            let event = rows[..=at].iter().rev().map(|row| row.0).find(|name| !name.is_empty()).unwrap_or("");
            let name = fragment(event.split(", ").enumerate().map(|(i, e)| ((i > 0).then_some(", "), Code::new(e))));
            let detail = if detail.is_empty() { Markup::new() } else { inline(&detail.replace("{ ", "`{ ").replace(" }", " }`")) };
            TR::new((TH::row(name), TD::new(*by).label("Sent by"), TD::new(detail).label("detail")))
        }))),
    ))
    .caption("Events")
    .caption_hidden(true)
    .density(TableDensity::Compact)
    .stack(true)
}

fn functions() -> Table {
    let rows: &[(&str, &str)] = &[
        ("open(target), close(target)", "Opens or closes a dialog, sheet, drawer, popover or command palette: the element, or its id."),
        ("toast(text) or toast({ title, description, tone, duration, action })", "Shows a toast and returns its id. Also `toast.success`, `toast.error`, `toast.warning`, `toast.info`, `toast.update(id, ..)`, `toast.dismiss(id)` and `toast.promise(promise, { loading, success, error })`."),
        ("setTheme(theme)", "Sets `light`, `dark` or `auto` and remembers it."),
        ("setLoading(button, on)", "Shows or removes a button's spinner; a busy button ignores presses."),
        ("setProgress(element, value)", "Moves a Progress, ProgressRing or Meter to a value."),
        ("selectTab(tab), setStep(stepper, index)", "Selects a tab; moves a Stepper to a step."),
        ("setPage(pagination, page, pages)", "Redraws a Pagination of buttons for another page."),
        ("setRange(slider, from, to)", "Sets both ends of a RangeSlider."),
        ("setOptions(combobox, options, { loading, emptyText })", "Replaces a Combobox's suggestions, for search as you type."),
        ("map(element)", "Resolves to a Map's controls: `flyTo`, `fitBounds`, `getView`, `setMarkers`, and `setLayer(id, items, options)` for a layer named with `id`."),
        ("lightbox({ images, index, label })", "Opens the full-screen image viewer."),
        ("setBusy(form, on)", "Switches a MessageInput between its send button and its stop button."),
        ("init(root)", "Sets up components in markup the script cannot see arrive. Without an argument it also reads the page's language again."),
    ];
    Table::new((
        THead::new(TR::new((TH::new("Function"), TH::new("What it does")))),
        TBody::new(fragment(rows.iter().map(|(name, what)| TR::new((TH::row(Code::new(*name)), TD::new(inline(what)).label("What it does")))))),
    ))
    .caption("Functions of LogosUI")
    .caption_hidden(true)
    .density(TableDensity::Compact)
    .stack(true)
}

fn body() -> Markup {
    guide((
        (
            h2("unasked", "Nothing to call"),
            p("The script is one module, loaded by `Document`. It finds components by their class names and gives them their behaviour, and it watches the page: markup that arrives later, from a fetched fragment or from a library that swaps parts of the page, is set up as it is inserted. There is no start function and nothing to tear down."),
            p("It is split into a small file that every page loads and parts for kinds of components. A page with a date picker fetches the dates part; a page without one never does."),
        ),
        (
            h2("declarative", "Before you write any script"),
            p("Much of what looks like scripting is an option of a builder or an attribute:"),
            list(&[
                "`Button::opens(\"filters\")` opens the dialog, sheet, drawer or popover with that id, and `Button::closes_layer(true)` closes the one the button is in. So does any element with `data-lg-open=\"filters\"` or `data-lg-close`.",
                "`data-lg-toast=\"Saved\"` on a button or link shows a toast when it is pressed; `data-lg-toast-description` and `data-lg-toast-tone` complete it.",
                "A `name` on a Select, Combobox, DatePicker, Slider, Rating or SegmentedControl sends its value with the form around it, like any native field.",
                "An AlertDialog inside a form submits it when confirmed. A MessageInput or Questionnaire with an `action` posts there.",
                "`href` options turn pages, filters, sort headings and tree rows into links, which need no script at all.",
            ]),
        ),
        (
            h2("events", "Events"),
            p("Components say what happened with events that bubble, so one listener on the document, or on any element around a component, hears them. What changed is in `event.detail`. Native controls (inputs, checkboxes, radios, the single Slider, NativeSelect) send the browser's own `input` and `change` instead."),
            code(
                "js",
                r##"
document.addEventListener("lg:change", (event) => {
  if (event.target.matches("#years")) search({ years: event.detail.value });
});
"##,
            ),
            p("An event marked “can be cancelled” asks first: call `event.preventDefault()` and the component leaves the next step to you. A cancelled `lg:confirm`, for example, keeps the dialog open while you save, and `LogosUI.close` closes it when you are done."),
            events(),
        ),
        (
            h2("functions", "Functions"),
            p("`window.LogosUI` holds the few things a page may want to do to a component. Each loads the part it needs, so call them freely; those that load one return a promise."),
            functions(),
        ),
    ))
}
