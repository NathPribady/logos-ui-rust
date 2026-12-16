//! Every documentation page, in sidebar order. A page's content lives in pages/<slug>.rs (the overview is pages/home.rs).

pub struct NavPage {
    pub slug: &'static str,
    pub title: &'static str,
    /// Extra words the search should match: the components documented on the page.
    pub keywords: &'static str,
}

pub struct NavGroup {
    pub label: &'static str,
    pub pages: &'static [NavPage],
}

const fn p(slug: &'static str, title: &'static str, keywords: &'static str) -> NavPage {
    NavPage { slug, title, keywords }
}

pub const NAV: &[NavGroup] = &[
    NavGroup {
        label: "Get started",
        pages: &[
            p("", "Overview", ""),
            p("installation", "Installation", "setup cargo crate css script worker axum maud cloudflare"),
            p("theming", "Theming", "tokens dark mode brand colours variables"),
            p("localization", "Localization", "Locale i18n Indonesian language translate messages"),
            p("scripting", "Script and events", "javascript LogosUI lg:change lg:select events functions toast open close init"),
            p("accessibility", "Accessibility", "WCAG a11y keyboard screen reader contrast"),
        ],
    },
    NavGroup {
        label: "Foundations",
        pages: &[
            p("colors", "Colours", "palette tokens contrast chart"),
            p("typography", "Typography", "Heading Text Lead Link Kbd Code Blockquote"),
            p("layout", "Layout", "Container Stack Grid Section Separator AspectRatio ScrollArea"),
            p("icons", "Icons", "icon svg"),
        ],
    },
    NavGroup {
        label: "Actions",
        pages: &[
            p("button", "Button", "ButtonGroup link loading"),
            p("toggle", "Toggle and chips", "Toggle SegmentedControl ToggleGroup Chip filter pills"),
            p("toolbar", "Toolbar", "Toolbar roving"),
            p("share", "Copy and share", "CopyButton ShareButton clipboard"),
        ],
    },
    NavGroup {
        label: "Forms",
        pages: &[
            p("field", "Field and form", "Field Fieldset Form Label validation error"),
            p("input", "Input", "Input Textarea InputGroup NativeSelect"),
            p("inputs", "Search, password, number, code", "SearchInput PasswordInput NumberInput InputOTP one-time"),
            p("checkbox", "Checkbox, radio, switch", "Checkbox CheckboxGroup Radio RadioGroup Switch"),
            p("select", "Select", "Select listbox dropdown"),
            p("combobox", "Combobox", "Combobox MultiSelect autocomplete tags"),
            p("slider", "Slider", "Slider RangeSlider histogram year range"),
            p("date-picker", "Date picker", "Calendar RangeCalendar DatePicker DateRangePicker"),
            p("file-upload", "File upload", "FileUpload dropzone"),
            p("rating", "Rating", "Rating stars"),
            p("questionnaire", "Questionnaire", "Questionnaire survey onboarding intake wizard multi-step"),
        ],
    },
    NavGroup {
        label: "Data display",
        pages: &[
            p("card", "Card", "Card CardHeader CardTitle"),
            p("item", "Item and media card", "Item ItemGroup MediaCard result list cover"),
            p("badge", "Badge and avatar", "Badge Avatar AvatarGroup tag"),
            p("stat", "Stat", "Stat number tile KPI"),
            p("description-list", "Description list", "DescriptionList metadata key facts"),
            p("table", "Table", "Table TH TD sort stack"),
            p("data-table", "Data table", "DataTable sort search pagination selection"),
            p("timeline", "Timeline and stepper", "Timeline TimelineItem Stepper chronology"),
            p("trace", "Step log", "Trace TraceStep progress log steps status import"),
            p("tree", "Tree", "Tree hierarchy collections"),
            p("facet", "Facets", "FacetGroup FacetList filters sidebar"),
            p("progress", "Progress and loading", "Progress ProgressRing Meter Spinner Skeleton"),
        ],
    },
    NavGroup {
        label: "Charts and maps",
        pages: &[
            p("bar-chart", "Bar chart", "BarChart stacked grouped"),
            p("line-chart", "Line chart", "LineChart area trend"),
            p("mini-charts", "Bar list, sparkline, parts of a whole", "BarList Sparkline SegmentedBar ranking donut"),
            p("chart-frame", "Legend and chart frame", "Legend LegendRamp ChartFrame ChartTooltip"),
            p("map", "Map", "Map MapMarker MapPoints MapBubbles MapLines tiles OpenStreetMap"),
            p("geo-map", "Region map", "GeoMap choropleth GeoJSON"),
        ],
    },
    NavGroup { label: "Feedback", pages: &[p("alert", "Alert, callout, banner", "Alert Callout Banner"), p("toast", "Toast", "toast Toaster Toast notification flash message"), p("empty", "Empty state", "Empty")] },
    NavGroup {
        label: "Overlays",
        pages: &[
            p("dialog", "Dialog", "Dialog AlertDialog modal confirm"),
            p("sheet", "Sheet and drawer", "Sheet Drawer side panel bottom"),
            p("popover", "Popover and tooltip", "Popover Tooltip HoverCard InfoTip"),
            p("menu", "Menu", "Menu MenuItem ContextMenu Menubar dropdown"),
            p("command", "Command palette", "Command CommandDialog search"),
        ],
    },
    NavGroup {
        label: "Navigation",
        pages: &[
            p("navbar", "Navbar and footer", "Navbar NavLink NavDropdown Footer BottomNav"),
            p("sidebar", "Sidebar", "SidebarLayout SidebarGroup SidebarItem TableOfContents BackToTop"),
            p("tabs", "Tabs", "Tabs tab panel"),
            p("accordion", "Accordion and disclosure", "Accordion Collapsible Details ShowMore"),
            p("pagination", "Breadcrumb and pagination", "Breadcrumb Pagination"),
            p("page-header", "Page header", "PageHeader SectionHeader"),
        ],
    },
    NavGroup {
        label: "Content and media",
        pages: &[
            p("prose", "Prose", "Prose Highlight article markdown"),
            p("code", "Code and citation", "CodeBlock Snippet Citation"),
            p("carousel", "Carousel", "Carousel slides"),
            p("gallery", "Gallery and lightbox", "Gallery Lightbox images"),
            p("media", "Video and audio", "VideoEmbed AudioPlayer youtube"),
            p("resizable", "Resizable panes", "Resizable splitter"),
            p("chat", "Conversation", "MessageList Message Bubble Attachment Marker MessageInput chat comments thread help desk"),
        ],
    },
    NavGroup {
        label: "Patterns",
        pages: &[
            p("pattern-search", "Search results", "facets results list"),
            p("pattern-record", "Record page", "detail metadata citation"),
            p("pattern-map", "Map explorer", "map filters timeline"),
            p("pattern-dashboard", "Dashboard", "stats charts table"),
        ],
    },
];

/// The file name of a page: `index.html` for the overview.
pub fn href(slug: &str) -> String {
    if slug.is_empty() {
        "./".to_string()
    } else {
        format!("./{slug}.html")
    }
}
