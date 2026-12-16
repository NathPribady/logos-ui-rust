//! The pages of the site. Each module's own source is kept beside it: examples show their code from it.

use crate::site::Page;

macro_rules! pages {
    ($($slug:literal => $module:ident,)*) => {
        $(mod $module;)*
        /// Every page with its slug and its source text.
        pub fn all() -> Vec<(&'static str, Page, &'static str)> {
            vec![$(($slug, $module::page(), include_str!(concat!(stringify!($module), ".rs"))),)*]
        }
    };
}

pages! {
    "" => home,
    "installation" => installation,
    "theming" => theming,
    "localization" => localization,
    "scripting" => scripting,
    "accessibility" => accessibility,
    "colors" => colors,
    "typography" => typography,
    "layout" => layout,
    "button" => button,
    "toggle" => toggle,
    "toolbar" => toolbar,
    "share" => share,
    "field" => field,
    "input" => input,
    "inputs" => inputs,
    "checkbox" => checkbox,
    "select" => select,
    "combobox" => combobox,
    "rating" => rating,
    "slider" => slider,
    "date-picker" => date_picker,
    "facet" => facet,
    "file-upload" => file_upload,
    "card" => card,
    "badge" => badge,
    "progress" => progress,
    "stat" => stat,
    "mini-charts" => mini_charts,
    "chart-frame" => chart_frame,
    "bar-chart" => bar_chart,
    "line-chart" => line_chart,
    "map" => map,
    "geo-map" => geo_map,
    "pattern-search" => pattern_search,
    "pattern-record" => pattern_record,
    "pattern-map" => pattern_map,
    "pattern-dashboard" => pattern_dashboard,
    "table" => table,
    "data-table" => data_table,
    "item" => item,
    "carousel" => carousel,
    "media" => media,
    "gallery" => gallery,
    "description-list" => description_list,
    "timeline" => timeline,
    "alert" => alert,
    "toast" => toast,
    "chat" => chat,
    "trace" => trace,
    "questionnaire" => questionnaire,
    "dialog" => dialog,
    "sheet" => sheet,
    "popover" => popover,
    "menu" => menu,
    "command" => command,
    "navbar" => navbar,
    "sidebar" => sidebar,
    "tree" => tree,
    "tabs" => tabs,
    "accordion" => accordion,
    "pagination" => pagination,
    "prose" => prose,
    "code" => code,
    "icons" => icons,
    "resizable" => resizable,
    "empty" => empty,
    "page-header" => page_header,
}
