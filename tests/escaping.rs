//! Text given to a component must never become markup, wherever the component writes it: element content,
//! attributes, or the JSON that charts and maps hand to the script.

use logosid_ui::prelude::*;
use logosid_ui::Date;

const HOSTILE: &str = "\"><script>alert(1)</script><img src=x onerror=alert(1)>'&lt;</script><!--";

fn check(name: &str, html: Markup) {
    let html = html.into_string();
    for needle in ["<script>alert", "<img src=x", "</script><!--", "<!--"] {
        // The library writes script elements of its own (the data of charts and maps), so look for the payload only.
        assert!(!html.contains(needle), "{name} let markup through ({needle}):\n{html}");
    }
    assert!(html.contains("alert(1)"), "{name} dropped its text");
}

#[test]
fn text_stays_text() {
    let h = HOSTILE;
    check("Button", Button::new(h).attr("aria-label", h).render());
    check("Button href", Button::new(h).href(h).render());
    check("Badge", Badge::new(h).render());
    check("Alert", Alert::new(h).title(h).render());
    check("Callout", Callout::new(h).title(h).render());
    check("Card", Card::new((CardTitle::new(h), CardDescription::new(h))).render());
    check("Heading", Heading::new(h).render());
    check("Link", Link::new(h, h).render());
    check("Input", Input::new().value(h).placeholder(h).name(h).render());
    check("Textarea", Textarea::new().value(h).placeholder(h).render());
    check("Field", Field::new(h, Input::new()).hint(h).error(h).render());
    check("NativeSelect", NativeSelect::new([(h, h)]).placeholder(h).render());
    check("Select", Select::new([(h, h)]).placeholder(h).name(h).render());
    check("Combobox", Combobox::new([(h, h)]).placeholder(h).empty_text(h).render());
    check("Checkbox", Checkbox::new(h).description(h).name(h).value(h).render());
    check("RadioGroup", RadioGroup::new(h, h, [(h, h)]).render());
    check("SegmentedControl", SegmentedControl::new(h, [(h, h)]).name(h).render());
    check("Chip", Chip::new(h).removable(true).remove_label(h).render());
    check("Tabs", Tabs::new(h).tab(h, h, h).render());
    check("Accordion", Accordion::new().item(h, h, h).render());
    check("Table", Table::new(TBody::new(TR::new((TH::row(h), TD::new(h).label(h))))).caption(h).render());
    check("DataTable", DataTable::new(h, [DataTableColumn::new(h, h).sortable(true)]).rows([DataTableRow::new(h).cell(h)]).searchable(true).render());
    check("Pagination", Pagination::new(2, 5).href(h).label(h).render());
    check("Breadcrumb", Breadcrumb::new([BreadcrumbItem::new(h, h), BreadcrumbItem::current(h)]).render());
    check("Dialog", Dialog::new(h).description(h).trigger(Button::new(h)).child(h).render());
    check("Tooltip", Tooltip::new(h, Button::new(h)).render());
    check("Menu", Menu::new(Button::new(h), MenuItem::new(h)).render());
    check("Toast", Toaster::new().toast(Toast::new(h).description(h)).render());
    check("Empty", Empty::new(h).description(h).render());
    check("Stat", Stat::new(h, h).description(h).render());
    check("Item", Item::new(h).href(h).meta(h).eyebrow(h).description(h).render());
    check("Highlight", Highlight::new(h, "onerror img").render());
    check("CodeBlock", CodeBlock::new(h).language("rust").title(h).render());
    check("CodeBlock html", CodeBlock::new(h).language("html").render());
    check("Snippet", Snippet::new(h).prefix(h).render());
    check("Tree", Tree::new(h, [TreeNode::new(h, h).href(h)]).render());
    check("FacetList", FacetGroup::new(h, FacetList::new(h, [FacetOption::new(h, h)]).name(h)).render());
    check("Slider", Field::new(h, Slider::new().value_format(h).show_value(true).name(h)).render());
    check("DatePicker", DatePicker::new().name(h).placeholder(h).render());
    check("Calendar", Calendar::new(Date::new(2026, 8, 17).expect("a real date")).attr("aria-label", h).render());
    check("Message", MessageList::new(h, Message::new((Bubble::new(h), Attachment::new(h).meta(h).href(h))).name(h).time(h)).render());
    check("MessageInput", MessageInput::new(h).placeholder(h).name(h).action(h).hint(h).render());
    check("Questionnaire", Questionnaire::new(h, [Question::single(h, h, [QuestionOption::new(h, h)])]).render());
    check("Trace", Trace::new(TraceStep::new(h).description(h)).attr("aria-label", h).render());
    check("Sparkline", Sparkline::new(h, [1.0, 2.0]).render());
    check("BarList", BarList::new(h, [(h, 3.0)]).render());
    check("SegmentedBar", SegmentedBar::new(h, [(h, 3)]).render());
    check("Carousel", Carousel::new(h, [el("div").child(h)]).render());
    check("Gallery", Gallery::new(h, [GalleryImage::new(h, h).caption(h)]).render());
    check("AudioPlayer", AudioPlayer::new(h, h).description(h).render());
    check("VideoEmbed", VideoEmbed::new(h).src(h).poster(h).render());
    check("Document", Document::new(h).description(h).lang(h).body(h).render());
}

/// Charts and maps carry their data to the script as JSON inside a script element: nothing in it may end that element.
#[test]
fn data_for_the_script_cannot_break_out() {
    let h = HOSTILE;
    check("BarChart", BarChart::new(h, h, [h], [ChartSeries::new(h, [1.0])]).description(h).render());
    check("LineChart", LineChart::new(h, h, [h, h], [ChartSeries::new(h, [1.0, 2.0])]).render());
    check("Map", Map::new(h).marker(MapMarker::new(106.8, -6.2, h).popup(h).id(h)).tile_url(h).attribution(h).render());
    check("Map points", Map::new(h).points(MapPoints::new([MapPoint::new(106.8, -6.2).label(h)])).render());
    check("Map bubbles", Map::new(h).bubbles(MapBubbles::new([MapBubble::new(106.8, -6.2, 4.0).label(h)])).render());
    let feature = logosid_ui::geo::GeoFeature::new(h, h).ring([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]);
    check("GeoMap", GeoMap::new(h, [feature]).values([(h, 3.0)]).value_label(h).render());
}

/// `raw` is the one way to pass markup through, and it is explicit.
#[test]
fn raw_is_the_only_way_in() {
    assert!(Text::new("<b>bold</b>").render().as_str().ends_with(">&lt;b&gt;bold&lt;/b&gt;</p>"));
    assert!(Text::new(raw("<b>bold</b>")).render().as_str().ends_with("><b>bold</b></p>"));
}
