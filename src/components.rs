//! The components, one module per family.

macro_rules! modules {
    ($($name:ident)*) => {$(
        mod $name;
        pub use $name::*;
    )*};
}

modules! {
    alert
    badge
    button
    calendar
    card
    chat
    chart
    checkbox
    code
    command
    content
    data_table
    dialog
    empty
    facet
    field
    input
    inputs
    item
    layout
    legend
    map
    media
    menu
    mini_charts
    navbar
    navigation
    page_header
    popover
    progress
    questionnaire
    resizable
    select
    sidebar
    slider
    table
    tabs
    toast
    toggle
    tree
    typography
}
