use iced::border;
use iced::widget::{
    button, column, container, row, scrollable, text, text_editor, text_input, Space,
};
use iced::{application, clipboard, Color, Element, Length, Settings, Size, Task, Theme};
use mucaas_toys::tools;
use std::fmt;

fn main() -> iced::Result {
    application("Mucaa’s Toys", App::update, App::view)
        .theme(App::theme)
        .settings(Settings {
            antialiasing: true,
            ..Settings::default()
        })
        .window_size(Size::new(1348.0, 920.0))
        .centered()
        .run_with(|| (App::default(), Task::none()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    JsonFormat,
    JsonMinify,
    XmlBeautify,
    XmlMinify,
    SqlFormatter,
    CssMinify,
    JsMinify,
    HtmlMinify,
    YamlToJson,
    JsonToYaml,
    QueryToJson,
    UrlParser,
    NumberBase,
    JsonToCsv,
    CsvToJson,
    HtmlToJsx,
    StringCase,
    Slugify,
    LineSortDedupe,
    JsonStringEscape,
    JsonStringUnescape,
    Base64Encode,
    Base64Decode,
    Base64ImageInfo,
    BasicAuthEncode,
    BasicAuthDecode,
    UrlEncode,
    UrlDecode,
    HtmlEntityEncode,
    HtmlEntityDecode,
    BackslashEscape,
    BackslashUnescape,
    HexToAscii,
    AsciiToHex,
    SvgToCssDataUri,
    MimeLookup,
    CertificateDecoder,
    UuidUlidInspector,
    JwtDebugger,
    UnixTime,
    RegexTester,
    TextDiff,
    StringInspector,
    MarkdownPreview,
    CronParser,
    ColorConverter,
    HashGenerator,
    UuidGenerator,
    RandomString,
    LoremIpsum,
    QrGenerator,
}

impl Tool {
    const ALL: [Tool; 51] = [
        Tool::JsonFormat,
        Tool::JsonMinify,
        Tool::XmlBeautify,
        Tool::XmlMinify,
        Tool::SqlFormatter,
        Tool::CssMinify,
        Tool::JsMinify,
        Tool::HtmlMinify,
        Tool::LineSortDedupe,
        Tool::YamlToJson,
        Tool::JsonToYaml,
        Tool::QueryToJson,
        Tool::UrlParser,
        Tool::NumberBase,
        Tool::JsonToCsv,
        Tool::CsvToJson,
        Tool::HtmlToJsx,
        Tool::StringCase,
        Tool::Slugify,
        Tool::JsonStringEscape,
        Tool::JsonStringUnescape,
        Tool::SvgToCssDataUri,
        Tool::MimeLookup,
        Tool::Base64Encode,
        Tool::Base64Decode,
        Tool::BasicAuthEncode,
        Tool::BasicAuthDecode,
        Tool::UrlEncode,
        Tool::UrlDecode,
        Tool::HtmlEntityEncode,
        Tool::HtmlEntityDecode,
        Tool::BackslashEscape,
        Tool::BackslashUnescape,
        Tool::HexToAscii,
        Tool::AsciiToHex,
        Tool::CertificateDecoder,
        Tool::Base64ImageInfo,
        Tool::UuidUlidInspector,
        Tool::JwtDebugger,
        Tool::UnixTime,
        Tool::RegexTester,
        Tool::TextDiff,
        Tool::StringInspector,
        Tool::MarkdownPreview,
        Tool::CronParser,
        Tool::ColorConverter,
        Tool::HashGenerator,
        Tool::UuidGenerator,
        Tool::RandomString,
        Tool::LoremIpsum,
        Tool::QrGenerator,
    ];

    fn category(self) -> &'static str {
        match self {
            Tool::JsonFormat
            | Tool::JsonMinify
            | Tool::XmlBeautify
            | Tool::XmlMinify
            | Tool::SqlFormatter
            | Tool::CssMinify
            | Tool::JsMinify
            | Tool::HtmlMinify
            | Tool::LineSortDedupe => "Format, Validate, Minify",
            Tool::YamlToJson
            | Tool::JsonToYaml
            | Tool::QueryToJson
            | Tool::UrlParser
            | Tool::NumberBase
            | Tool::JsonToCsv
            | Tool::CsvToJson
            | Tool::HtmlToJsx
            | Tool::StringCase
            | Tool::Slugify
            | Tool::JsonStringEscape
            | Tool::JsonStringUnescape
            | Tool::SvgToCssDataUri
            | Tool::MimeLookup => "Data Converter",
            Tool::JwtDebugger
            | Tool::UnixTime
            | Tool::RegexTester
            | Tool::TextDiff
            | Tool::StringInspector
            | Tool::MarkdownPreview
            | Tool::CronParser
            | Tool::ColorConverter
            | Tool::UuidUlidInspector
            | Tool::Base64ImageInfo => "Inspect, Preview, Debug",
            Tool::UuidGenerator
            | Tool::RandomString
            | Tool::LoremIpsum
            | Tool::HashGenerator
            | Tool::QrGenerator => "Generators",
            Tool::Base64Encode
            | Tool::Base64Decode
            | Tool::BasicAuthEncode
            | Tool::BasicAuthDecode
            | Tool::UrlEncode
            | Tool::UrlDecode
            | Tool::HtmlEntityEncode
            | Tool::HtmlEntityDecode
            | Tool::BackslashEscape
            | Tool::BackslashUnescape
            | Tool::HexToAscii
            | Tool::AsciiToHex
            | Tool::CertificateDecoder => "Encoder, Decoder",
        }
    }

    fn sample(self) -> &'static str {
        match self {
            Tool::JsonFormat | Tool::JsonMinify | Tool::JsonToYaml => SAMPLE_JSON,
            Tool::XmlBeautify | Tool::XmlMinify => "<root><item id=\"1\">Mucaa</item><item id=\"2\">Toys</item></root>",
            Tool::SqlFormatter => "select id,name,email from users where active = true order by created_at desc limit 10",
            Tool::CssMinify => "/* theme */\n.card {\n  color: red;\n  margin: 0 auto;\n}",
            Tool::JsMinify => "// sample\nconst name = 'Mucaa';\nconsole.log(name + ' Toys');",
            Tool::HtmlMinify => "<main>\n  <!-- greeting -->\n  <h1>Mucaa’s Toys</h1>\n</main>",
            Tool::YamlToJson => "name: Mucaa’s Toys\nnative: true\ntools:\n  - json\n  - jwt\n  - diff",
            Tool::QueryToJson => "q=mucaa%20toys&page=1&sort=desc",
            Tool::UrlParser => "https://devutils.com/screenshots?tool=json#demo",
            Tool::NumberBase => "0x2A",
            Tool::JsonToCsv => r#"[{"name":"Mucaa","tool":"JSON"},{"name":"Toys","tool":"JWT"}]"#,
            Tool::CsvToJson => "name,tool\nMucaa,JSON\nToys,JWT",
            Tool::HtmlToJsx => r#"<label for="name" class="field">Name</label>"#,
            Tool::StringCase => "hello mucaa toys",
            Tool::Slugify => "Mucaa’s Toys: Dev Utils Native Toolbox!",
            Tool::LineSortDedupe => "banana\napple\nbanana\npear",
            Tool::JsonStringEscape => "hello\n\"mucaa\"",
            Tool::JsonStringUnescape => r#""hello\n\"mucaa\"""#,
            Tool::Base64Encode => "hello mucaa",
            Tool::Base64Decode => "aGVsbG8gbXVjYWE=",
            Tool::Base64ImageInfo => "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/p9sAAAAASUVORK5CYII=",
            Tool::BasicAuthEncode => "mucaa:toys",
            Tool::BasicAuthDecode => "Basic bXVjYWE6dG95cw==",
            Tool::UrlEncode => "hello mucaa?toy=dev utils",
            Tool::UrlDecode => "hello%20mucaa%3Ftoy%3Ddev%20utils",
            Tool::HtmlEntityEncode => "<mucaa & toys>\"",
            Tool::HtmlEntityDecode => "&lt;mucaa &amp; toys&gt;&quot;",
            Tool::BackslashEscape => "hello\n\"mucaa\"",
            Tool::BackslashUnescape => "hello\\n\\\"mucaa\\\"",
            Tool::HexToAscii => "48 65 6C 6C 6F",
            Tool::AsciiToHex => "Hello",
            Tool::SvgToCssDataUri => r##"<svg viewBox="0 0 10 10"><path fill="#fff" d="M0 0h10v10H0z"/></svg>"##,
            Tool::MimeLookup => "json",
            Tool::CertificateDecoder => "-----BEGIN CERTIFICATE-----\nSGVsbG8=\n-----END CERTIFICATE-----",
            Tool::UuidUlidInspector => "550e8400-e29b-41d4-a716-446655440000",
            Tool::JwtDebugger => "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJtdWNhYSIsImFkbWluIjp0cnVlfQ.signature",
            Tool::UnixTime => "1714500000",
            Tool::RegexTester => "mucaa|toys\nhello mucaa\ndev toys\nother",
            Tool::TextDiff => "a\nb\n---\na\nc",
            Tool::StringInspector => "Mucaa’s Toys\nDeveloper toolbox",
            Tool::MarkdownPreview => "# Mucaa’s Toys\n\n- JSON\n- JWT\n- Diff",
            Tool::CronParser => "*/5 * * * *",
            Tool::ColorConverter => "#FF6363",
            Tool::HashGenerator => "Mucaa’s Toys",
            Tool::UuidGenerator | Tool::RandomString => "32",
            Tool::LoremIpsum => "2",
            Tool::QrGenerator => "https://devutils.com/",
        }
    }

    fn from_suggestion(label: &str) -> Option<Self> {
        match label {
            "JSON Format/Validate" => Some(Tool::JsonFormat),
            "JSON Minify" => Some(Tool::JsonMinify),
            "XML Beautify" => Some(Tool::XmlBeautify),
            "HTML Minify" => Some(Tool::HtmlMinify),
            "SQL Formatter" => Some(Tool::SqlFormatter),
            "JSON to YAML" => Some(Tool::JsonToYaml),
            "JSON to CSV" => Some(Tool::JsonToCsv),
            "URL Parser" => Some(Tool::UrlParser),
            "Query String to JSON" => Some(Tool::QueryToJson),
            "JWT Debugger" => Some(Tool::JwtDebugger),
            "Unix Time Converter" => Some(Tool::UnixTime),
            "Base64 String Decode" => Some(Tool::Base64Decode),
            "Base64 Image Info" => Some(Tool::Base64ImageInfo),
            "Basic Auth Encode" => Some(Tool::BasicAuthEncode),
            "URL Decode" => Some(Tool::UrlDecode),
            "Line Sort/Dedupe" => Some(Tool::LineSortDedupe),
            "Text Diff Checker" => Some(Tool::TextDiff),
            "Hash Generator" => Some(Tool::HashGenerator),
            "HTML Entity Encode/Decode" => Some(Tool::HtmlEntityDecode),
            "Color Converter" => Some(Tool::ColorConverter),
            "Certificate Decoder" => Some(Tool::CertificateDecoder),
            "UUID/ULID Inspector" => Some(Tool::UuidUlidInspector),
            "String Inspector" => Some(Tool::StringInspector),
            _ => None,
        }
    }
}

impl fmt::Display for Tool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Tool::JsonFormat => "JSON Format/Validate",
            Tool::JsonMinify => "JSON Minify",
            Tool::XmlBeautify => "XML Beautify",
            Tool::XmlMinify => "XML Minify",
            Tool::SqlFormatter => "SQL Formatter",
            Tool::CssMinify => "CSS Minify",
            Tool::JsMinify => "JavaScript Minify",
            Tool::HtmlMinify => "HTML Minify",
            Tool::YamlToJson => "YAML to JSON",
            Tool::JsonToYaml => "JSON to YAML",
            Tool::QueryToJson => "Query String to JSON",
            Tool::UrlParser => "URL Parser",
            Tool::NumberBase => "Number Base Converter",
            Tool::JsonToCsv => "JSON to CSV",
            Tool::CsvToJson => "CSV to JSON",
            Tool::HtmlToJsx => "HTML to JSX",
            Tool::StringCase => "String Case Converter",
            Tool::Slugify => "Slugify String",
            Tool::LineSortDedupe => "Line Sort/Dedupe",
            Tool::JsonStringEscape => "JSON String Escape",
            Tool::JsonStringUnescape => "JSON String Unescape",
            Tool::Base64Encode => "Base64 String Encode",
            Tool::Base64Decode => "Base64 String Decode",
            Tool::Base64ImageInfo => "Base64 Image Info",
            Tool::BasicAuthEncode => "Basic Auth Encode",
            Tool::BasicAuthDecode => "Basic Auth Decode",
            Tool::UrlEncode => "URL Encode",
            Tool::UrlDecode => "URL Decode",
            Tool::HtmlEntityEncode => "HTML Entity Encode",
            Tool::HtmlEntityDecode => "HTML Entity Decode",
            Tool::BackslashEscape => "Backslash Escape",
            Tool::BackslashUnescape => "Backslash Unescape",
            Tool::HexToAscii => "Hex to ASCII",
            Tool::AsciiToHex => "ASCII to Hex",
            Tool::SvgToCssDataUri => "SVG to CSS Data URI",
            Tool::MimeLookup => "MIME Type Lookup",
            Tool::CertificateDecoder => "Certificate Decoder",
            Tool::UuidUlidInspector => "UUID/ULID Inspector",
            Tool::JwtDebugger => "JWT Debugger",
            Tool::UnixTime => "Unix Time Converter",
            Tool::RegexTester => "RegExp Tester",
            Tool::TextDiff => "Text Diff Checker",
            Tool::StringInspector => "String Inspector",
            Tool::MarkdownPreview => "Markdown Preview",
            Tool::CronParser => "Cron Job Parser",
            Tool::ColorConverter => "Color Converter",
            Tool::HashGenerator => "Hash Generator",
            Tool::UuidGenerator => "UUID/ULID Generate",
            Tool::RandomString => "Random String Generator",
            Tool::LoremIpsum => "Lorem Ipsum Generator",
            Tool::QrGenerator => "QR Code Generator",
        };
        write!(f, "{name}")
    }
}

#[derive(Debug, Clone)]
enum Message {
    ToolSelected(Tool),
    SearchChanged(String),
    InputEdited(text_editor::Action),
    Run,
    Clear,
    LoadSample,
    CopyInput,
    CopyOutput,
    SwapInputOutput,
    PasteFromClipboard,
    ClipboardLoaded(Option<String>),
    ApplySmartSuggestion(Tool),
}

#[derive(Debug, Clone, Copy)]
struct Palette {
    background: Color,
    panel: Color,
    elevated: Color,
    editor: Color,
    border: Color,
    text: Color,
    text_soft: Color,
    muted: Color,
    dim: Color,
    accent: Color,
    accent_soft: Color,
}

impl Palette {
    fn for_theme(theme: &Theme) -> Self {
        if matches!(theme, Theme::Light) {
            Self {
                background: Color::from_rgb8(247, 248, 250),
                panel: Color::WHITE,
                elevated: Color::from_rgb8(241, 243, 245),
                editor: Color::from_rgb8(252, 253, 255),
                border: Color::from_rgb8(223, 227, 232),
                text: Color::from_rgb8(23, 25, 31),
                text_soft: Color::from_rgb8(48, 52, 62),
                muted: Color::from_rgb8(107, 114, 128),
                dim: Color::from_rgb8(151, 158, 170),
                accent: Color::from_rgb8(0, 122, 255),
                accent_soft: Color::from_rgba8(0, 122, 255, 0.10),
            }
        } else {
            Self {
                background: Color::from_rgb8(11, 12, 15),
                panel: Color::from_rgb8(17, 19, 24),
                elevated: Color::from_rgb8(23, 26, 33),
                editor: Color::from_rgb8(11, 12, 15),
                border: Color::from_rgb8(37, 42, 51),
                text: Color::from_rgb8(230, 232, 236),
                text_soft: Color::from_rgb8(198, 203, 212),
                muted: Color::from_rgb8(140, 147, 159),
                dim: Color::from_rgb8(98, 105, 118),
                accent: Color::from_rgb8(0, 122, 255),
                accent_soft: Color::from_rgba8(0, 122, 255, 0.16),
            }
        }
    }
}

struct App {
    selected_tool: Tool,
    search: String,
    input: text_editor::Content,
    output: String,
    theme: Theme,
}

impl Default for App {
    fn default() -> Self {
        let mut app = Self {
            selected_tool: Tool::JsonFormat,
            search: String::new(),
            input: text_editor::Content::with_text(SAMPLE_JSON),
            output: String::new(),
            theme: Theme::default(),
        };
        app.run_selected_tool();
        app
    }
}

impl App {
    fn theme(&self) -> Theme {
        self.theme.clone()
    }

    fn palette(&self) -> Palette {
        Palette::for_theme(&self.theme)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToolSelected(tool) => self.select_tool(tool),
            Message::SearchChanged(value) => self.search = value,
            Message::InputEdited(action) => {
                self.input.perform(action);
                self.run_selected_tool();
            }
            Message::Run => self.run_selected_tool(),
            Message::Clear => {
                self.input = text_editor::Content::new();
                self.output.clear();
            }
            Message::LoadSample => {
                self.input = text_editor::Content::with_text(self.selected_tool.sample());
                self.run_selected_tool();
            }
            Message::CopyInput => {
                return clipboard::write(self.input_text());
            }
            Message::CopyOutput => {
                if !self.output.is_empty() {
                    return clipboard::write(self.output.clone());
                }
            }
            Message::SwapInputOutput => {
                if !self.output.is_empty() {
                    let old_input = self.input_text();
                    self.input = text_editor::Content::with_text(&self.output);
                    self.output = old_input;
                }
            }
            Message::PasteFromClipboard => {
                return clipboard::read().map(Message::ClipboardLoaded);
            }
            Message::ClipboardLoaded(Some(contents)) if !contents.is_empty() => {
                self.input = text_editor::Content::with_text(&contents);
                if let Some(tool) = tools::detect_tools(&contents)
                    .into_iter()
                    .find_map(Tool::from_suggestion)
                {
                    self.selected_tool = tool;
                }
                self.run_selected_tool();
            }
            Message::ClipboardLoaded(_) => {}
            Message::ApplySmartSuggestion(tool) => self.select_tool_without_sample(tool),
        }
        Task::none()
    }

    fn select_tool(&mut self, tool: Tool) {
        self.selected_tool = tool;
        if self.input_text().trim().is_empty() {
            self.input = text_editor::Content::with_text(tool.sample());
        }
        self.run_selected_tool();
    }

    fn select_tool_without_sample(&mut self, tool: Tool) {
        self.selected_tool = tool;
        self.run_selected_tool();
    }

    fn view(&self) -> Element<'_, Message> {
        container(
            row![self.sidebar(), self.main_panel()]
                .spacing(14)
                .padding(14)
                .height(Length::Fill)
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(app_background)
        .into()
    }

    fn sidebar(&self) -> Element<'_, Message> {
        let palette = self.palette();
        let query = self.search.to_lowercase();
        let search = text_input("Search tools", &self.search)
            .on_input(Message::SearchChanged)
            .padding([9, 11])
            .size(14)
            .style(search_input_style);

        let mut list = column![search, Space::with_height(6)]
            .spacing(6)
            .width(Length::Fixed(282.0));
        let mut current_category = "";
        let mut visible = 0;

        for tool in Tool::ALL {
            let name = tool.to_string();
            let category = tool.category();
            if !query.is_empty()
                && !name.to_lowercase().contains(&query)
                && !category.to_lowercase().contains(&query)
            {
                continue;
            }
            if category != current_category {
                current_category = category;
                list = list.push(
                    container(text(category).size(11).color(
                        if matches!(self.theme, Theme::Light) {
                            Color::from_rgb8(126, 135, 148)
                        } else {
                            palette.dim
                        },
                    ))
                    .padding([5, 9])
                    .width(Length::Fill),
                );
            }

            let selected = tool == self.selected_tool;
            list = list.push(
                button(
                    row![
                        tool_icon_chip(tool, selected),
                        text(name).size(13).color(if selected {
                            palette.text
                        } else {
                            palette.text_soft
                        }),
                        Space::with_width(Length::Fill)
                    ]
                    .spacing(9)
                    .align_y(iced::Alignment::Center),
                )
                .width(Length::Fill)
                .padding([7, 9])
                .style(move |theme, status| tool_button_style(theme, selected, status))
                .on_press(Message::ToolSelected(tool)),
            );
            visible += 1;
        }

        if visible == 0 {
            list = list.push(
                container(text("No matches").size(13).color(palette.muted))
                    .padding([18, 4])
                    .width(Length::Fill),
            );
        }

        let sidebar_scrollbar = scrollable::Scrollbar::new()
            .width(3)
            .scroller_width(3)
            .margin(3)
            .spacing(10);

        container(
            scrollable(list.push(Space::with_height(14)))
                .direction(scrollable::Direction::Vertical(sidebar_scrollbar))
                .style(sidebar_scrollable_style),
        )
        .padding([12, 10])
        .width(Length::Fixed(322.0))
        .height(Length::Fill)
        .style(panel_style)
        .into()
    }

    fn main_panel(&self) -> Element<'_, Message> {
        let palette = self.palette();
        let run_label = if matches!(
            self.selected_tool,
            Tool::UuidGenerator | Tool::RandomString | Tool::LoremIpsum | Tool::QrGenerator
        ) {
            "Generate"
        } else {
            "Run"
        };

        let header = row![
            column![
                text(self.selected_tool.to_string())
                    .size(24)
                    .color(palette.text),
                text(self.selected_tool.category())
                    .size(12)
                    .color(palette.muted),
            ]
            .spacing(4)
            .width(Length::Fill),
            self.smart_detection_bar(),
        ]
        .spacing(12)
        .align_y(iced::Alignment::Center);

        let editor = column![
            section_header("Input", palette, None),
            container(row![
                line_number_gutter(self.input_text().lines().count().max(1), palette),
                text_editor(&self.input)
                    .height(Length::Fill)
                    .padding([14, 16])
                    .font(iced::Font::MONOSPACE)
                    .size(14)
                    .on_action(Message::InputEdited)
                    .placeholder("Paste input here…")
                    .style(code_text_editor_style)
            ])
            .height(Length::Fill)
            .width(Length::Fill)
            .style(editor_shell_style)
        ]
        .spacing(7)
        .height(Length::Fill)
        .width(Length::FillPortion(1));

        let output = column![
            section_header("Output", palette, Some("Read-only")),
            container(scrollable(row![
                line_number_gutter(self.output.lines().count().max(1), palette),
                self.output_code_view(palette),
            ]))
            .height(Length::Fill)
            .width(Length::Fill)
            .style(output_style)
        ]
        .spacing(7)
        .height(Length::Fill)
        .width(Length::FillPortion(1));

        let workbench = row![editor, output]
            .spacing(14)
            .height(Length::Fill)
            .width(Length::Fill);

        let primary_actions = row![
            button(text("Paste").size(15))
                .padding([10, 16])
                .style(secondary_button_style)
                .on_press(Message::PasteFromClipboard),
            button(text("Copy Output").size(15))
                .padding([10, 18])
                .style(primary_button_style)
                .on_press(Message::CopyOutput),
            Space::with_width(Length::Fill),
            button(text(run_label).size(13))
                .padding([7, 12])
                .style(quiet_button_style)
                .on_press(Message::Run),
        ]
        .spacing(10)
        .align_y(iced::Alignment::Center);

        let secondary_actions = row![
            button(text("Copy Input").size(13))
                .padding([7, 12])
                .style(quiet_button_style)
                .on_press(Message::CopyInput),
            button(text("Swap").size(13))
                .padding([7, 12])
                .style(quiet_button_style)
                .on_press(Message::SwapInputOutput),
            button(text("Sample").size(13))
                .padding([7, 12])
                .style(quiet_button_style)
                .on_press(Message::LoadSample),
            button(text("Clear").size(13))
                .padding([7, 12])
                .style(quiet_button_style)
                .on_press(Message::Clear),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        container(
            column![
                header,
                workbench,
                column![primary_actions, secondary_actions].spacing(8)
            ]
            .spacing(13)
            .height(Length::Fill),
        )
        .padding(20)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(panel_style)
        .into()
    }

    fn smart_detection_bar(&self) -> Element<'_, Message> {
        let palette = self.palette();
        let first_suggestion = tools::detect_tools(&self.input_text())
            .into_iter()
            .find_map(Tool::from_suggestion);

        if let Some(tool) = first_suggestion {
            if tool != self.selected_tool {
                return button(text(format!("Use {tool}")).size(13).color(palette.accent))
                    .padding([7, 12])
                    .style(smart_button_style)
                    .on_press(Message::ApplySmartSuggestion(tool))
                    .into();
            }
        }

        Space::with_width(Length::Shrink).into()
    }

    fn input_text(&self) -> String {
        self.input.text()
    }

    fn output_code_view(&self, palette: Palette) -> Element<'_, Message> {
        if self.output.is_empty() {
            return container(
                text("Auto-runs as you type. Results appear here.")
                    .size(14)
                    .font(iced::Font::MONOSPACE)
                    .color(palette.dim),
            )
            .padding([14, 16])
            .width(Length::Fill)
            .into();
        }

        let mut lines = column![].padding([14, 16]).spacing(0).width(Length::Fill);
        for line in self.output.lines() {
            lines = lines.push(output_line_view(line, palette));
        }
        lines.into()
    }

    fn run_selected_tool(&mut self) {
        let input = self.input_text();
        let result = match self.selected_tool {
            Tool::JsonFormat => tools::format_json(&input),
            Tool::JsonMinify => tools::minify_json(&input),
            Tool::XmlBeautify => tools::xml_beautify(&input),
            Tool::XmlMinify => tools::xml_minify(&input),
            Tool::SqlFormatter => Ok(tools::sql_format_lite(&input)),
            Tool::CssMinify => Ok(tools::css_minify(&input)),
            Tool::JsMinify => Ok(tools::js_minify_lite(&input)),
            Tool::HtmlMinify => Ok(tools::html_minify(&input)),
            Tool::YamlToJson => tools::yaml_to_json(&input),
            Tool::JsonToYaml => tools::json_to_yaml(&input),
            Tool::QueryToJson => tools::query_to_json(&input),
            Tool::UrlParser => tools::url_parse(&input),
            Tool::NumberBase => tools::number_base_convert(&input),
            Tool::JsonToCsv => tools::json_to_csv(&input),
            Tool::CsvToJson => tools::csv_to_json(&input),
            Tool::HtmlToJsx => Ok(tools::html_to_jsx(&input)),
            Tool::StringCase => Ok(tools::string_case_convert(&input)),
            Tool::Slugify => Ok(tools::slugify(&input)),
            Tool::LineSortDedupe => Ok(tools::line_sort_dedupe(&input)),
            Tool::JsonStringEscape => Ok(tools::json_string_escape(&input)),
            Tool::JsonStringUnescape => tools::json_string_unescape(&input),
            Tool::Base64Encode => Ok(tools::base64_encode(&input)),
            Tool::Base64Decode => tools::base64_decode(&input),
            Tool::Base64ImageInfo => tools::base64_image_info(&input),
            Tool::BasicAuthEncode => Ok(tools::basic_auth_encode(&input)),
            Tool::BasicAuthDecode => tools::basic_auth_decode(&input),
            Tool::UrlEncode => Ok(tools::url_encode(&input)),
            Tool::UrlDecode => tools::url_decode(&input),
            Tool::HtmlEntityEncode => Ok(tools::html_entity_encode(&input)),
            Tool::HtmlEntityDecode => Ok(tools::html_entity_decode(&input)),
            Tool::BackslashEscape => Ok(tools::backslash_escape(&input)),
            Tool::BackslashUnescape => tools::backslash_unescape(&input),
            Tool::HexToAscii => tools::hex_to_ascii(&input),
            Tool::AsciiToHex => Ok(tools::ascii_to_hex(&input)),
            Tool::SvgToCssDataUri => tools::svg_to_css_data_uri(&input),
            Tool::MimeLookup => Ok(tools::mime_lookup(&input)),
            Tool::CertificateDecoder => tools::certificate_decoder(&input),
            Tool::UuidUlidInspector => tools::uuid_ulid_inspect(&input),
            Tool::JwtDebugger => tools::jwt_debug(&input),
            Tool::UnixTime => tools::unix_time(&input),
            Tool::RegexTester => tools::regex_test(&input),
            Tool::TextDiff => tools::text_diff(&input),
            Tool::StringInspector => Ok(tools::string_inspector(&input)),
            Tool::MarkdownPreview => Ok(tools::markdown_preview(&input)),
            Tool::CronParser => tools::cron_parse_lite(&input),
            Tool::ColorConverter => tools::color_converter(&input),
            Tool::HashGenerator => Ok(tools::generate_hashes(&input)),
            Tool::UuidGenerator => Ok(tools::generate_ids()),
            Tool::RandomString => Ok(tools::random_string(&input)),
            Tool::LoremIpsum => Ok(tools::lorem_ipsum(&input)),
            Tool::QrGenerator => Ok(tools::qr_code_text(&input)),
        };
        match result {
            Ok(output) => {
                self.output = output;
            }
            Err(error) => {
                self.output = error;
            }
        }
    }
}

fn section_header<'a>(
    label: &'a str,
    palette: Palette,
    meta: Option<&'a str>,
) -> Element<'a, Message> {
    let mut header = row![
        text(label).size(12).color(palette.muted),
        Space::with_width(Length::Fill)
    ];
    if let Some(meta) = meta {
        header = header.push(text(meta).size(11).color(palette.dim));
    }
    header.align_y(iced::Alignment::Center).into()
}

fn line_number_gutter<'a>(line_count: usize, palette: Palette) -> Element<'a, Message> {
    let numbers = (1..=line_count)
        .map(|line| format!("{line:>3}"))
        .collect::<Vec<_>>()
        .join("\n");

    container(
        text(numbers)
            .size(13)
            .line_height(iced::widget::text::LineHeight::Relative(1.45))
            .font(iced::Font::MONOSPACE)
            .color(palette.dim),
    )
    .width(Length::Fixed(48.0))
    .height(Length::Shrink)
    .padding([14, 10])
    .style(gutter_style)
    .into()
}

fn tool_icon_chip(tool: Tool, selected: bool) -> Element<'static, Message> {
    let label = tool_icon_label(tool);
    container(
        text(label)
            .size(if label.len() > 2 { 9 } else { 10 })
            .font(iced::Font::MONOSPACE),
    )
    .width(Length::Fixed(25.0))
    .height(Length::Fixed(22.0))
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .style(move |theme| icon_chip_style(theme, selected, tool.category()))
    .into()
}

fn tool_icon_label(tool: Tool) -> &'static str {
    match tool {
        Tool::JsonFormat | Tool::JsonMinify => "{}",
        Tool::XmlBeautify | Tool::XmlMinify => "<>",
        Tool::SqlFormatter => "SQL",
        Tool::CssMinify => "CSS",
        Tool::JsMinify => "JS",
        Tool::HtmlMinify | Tool::HtmlToJsx | Tool::HtmlEntityEncode | Tool::HtmlEntityDecode => {
            "HTML"
        }
        Tool::YamlToJson | Tool::JsonToYaml => "YML",
        Tool::QueryToJson => "?=",
        Tool::UrlParser | Tool::UrlEncode | Tool::UrlDecode => "URL",
        Tool::NumberBase => "123",
        Tool::JsonToCsv | Tool::CsvToJson => "CSV",
        Tool::StringCase | Tool::Slugify | Tool::StringInspector => "Aa",
        Tool::LineSortDedupe => "≡",
        Tool::JsonStringEscape | Tool::JsonStringUnescape => "\"\\",
        Tool::Base64Encode | Tool::Base64Decode | Tool::Base64ImageInfo => "64",
        Tool::BasicAuthEncode | Tool::BasicAuthDecode => "BA",
        Tool::BackslashEscape | Tool::BackslashUnescape => "\\",
        Tool::HexToAscii | Tool::AsciiToHex => "0x",
        Tool::SvgToCssDataUri => "SVG",
        Tool::MimeLookup => "MIME",
        Tool::CertificateDecoder => "CRT",
        Tool::UuidUlidInspector | Tool::UuidGenerator => "ID",
        Tool::JwtDebugger => "JWT",
        Tool::UnixTime => "T",
        Tool::RegexTester => ".*",
        Tool::TextDiff => "±",
        Tool::MarkdownPreview => "MD",
        Tool::CronParser => "⏱",
        Tool::ColorConverter => "◐",
        Tool::HashGenerator => "#",
        Tool::RandomString => "RND",
        Tool::LoremIpsum => "¶",
        Tool::QrGenerator => "QR",
    }
}

fn app_background(theme: &Theme) -> container::Style {
    let palette = Palette::for_theme(theme);
    container::Style {
        background: Some(palette.background.into()),
        text_color: Some(palette.text),
        ..Default::default()
    }
}

fn panel_style(theme: &Theme) -> container::Style {
    let palette = Palette::for_theme(theme);
    container::Style {
        background: Some(palette.panel.into()),
        text_color: Some(palette.text),
        border: border::rounded(18).width(1).color(palette.border),
        shadow: iced::Shadow {
            color: if matches!(theme, Theme::Light) {
                Color::from_rgba8(17, 24, 39, 0.08)
            } else {
                Color::from_rgba8(0, 0, 0, 0.30)
            },
            offset: iced::Vector::new(0.0, 10.0),
            blur_radius: 28.0,
        },
    }
}

fn editor_shell_style(theme: &Theme) -> container::Style {
    let palette = Palette::for_theme(theme);
    container::Style {
        background: Some(palette.editor.into()),
        text_color: Some(palette.text),
        border: border::rounded(14)
            .width(1)
            .color(if matches!(theme, Theme::Light) {
                Color::from_rgb8(218, 224, 232)
            } else {
                palette.border
            }),
        shadow: iced::Shadow {
            color: if matches!(theme, Theme::Light) {
                Color::from_rgba8(17, 24, 39, 0.035)
            } else {
                Color::from_rgba8(0, 0, 0, 0.18)
            },
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 14.0,
        },
    }
}

fn output_style(theme: &Theme) -> container::Style {
    let palette = Palette::for_theme(theme);
    container::Style {
        background: Some(palette.editor.into()),
        text_color: Some(palette.text),
        border: border::rounded(14)
            .width(1)
            .color(if matches!(theme, Theme::Light) {
                Color::from_rgb8(218, 224, 232)
            } else {
                palette.border
            }),
        shadow: iced::Shadow {
            color: if matches!(theme, Theme::Light) {
                Color::from_rgba8(17, 24, 39, 0.035)
            } else {
                Color::from_rgba8(0, 0, 0, 0.18)
            },
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 14.0,
        },
    }
}

fn gutter_style(theme: &Theme) -> container::Style {
    let palette = Palette::for_theme(theme);
    container::Style {
        background: Some(
            if matches!(theme, Theme::Light) {
                Color::from_rgb8(244, 247, 251)
            } else {
                Color::from_rgb8(14, 16, 21)
            }
            .into(),
        ),
        text_color: Some(palette.dim),
        border: border::rounded(0).width(0),
        ..Default::default()
    }
}

fn output_line_color(line: &str, palette: Palette) -> Color {
    let trimmed = line.trim_start();
    if trimmed.starts_with("Invalid JSON") || trimmed.starts_with("Error") {
        return Color::from_rgb8(255, 69, 58);
    }
    if trimmed.starts_with('"') && trimmed.contains("\":") {
        return palette.accent;
    }
    if trimmed == "true" || trimmed == "false" || trimmed == "null" {
        return Color::from_rgb8(255, 149, 0);
    }
    if trimmed.parse::<f64>().is_ok() {
        return Color::from_rgb8(52, 199, 89);
    }
    palette.text
}

fn output_line_view<'a>(line: &str, palette: Palette) -> Element<'a, Message> {
    if line.trim_start().starts_with("Invalid JSON") || line.trim_start().starts_with("Error") {
        return text(line.to_string())
            .size(14)
            .line_height(iced::widget::text::LineHeight::Relative(1.45))
            .font(iced::Font::MONOSPACE)
            .color(Color::from_rgb8(255, 69, 58))
            .into();
    }

    let segments = json_line_segments(line, palette);
    if segments.len() <= 1 {
        return text(line.to_string())
            .size(14)
            .line_height(iced::widget::text::LineHeight::Relative(1.45))
            .font(iced::Font::MONOSPACE)
            .color(output_line_color(line, palette))
            .into();
    }

    let mut rendered = row![].spacing(0).height(Length::Shrink);
    for (segment, color) in segments {
        rendered = rendered.push(
            text(segment)
                .size(14)
                .line_height(iced::widget::text::LineHeight::Relative(1.45))
                .font(iced::Font::MONOSPACE)
                .color(color),
        );
    }
    rendered.into()
}

fn json_line_segments(line: &str, palette: Palette) -> Vec<(String, Color)> {
    let mut segments = Vec::new();
    let chars = line.chars().collect::<Vec<_>>();
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];
        if ch == '"' {
            let start = index;
            index += 1;
            let mut escaped = false;
            while index < chars.len() {
                let current = chars[index];
                index += 1;
                if escaped {
                    escaped = false;
                    continue;
                }
                if current == '\\' {
                    escaped = true;
                } else if current == '"' {
                    break;
                }
            }
            let token = chars[start..index].iter().collect::<String>();
            let is_key = chars[index..]
                .iter()
                .any(|c| !c.is_whitespace() && *c == ':');
            segments.push((
                token,
                if is_key {
                    palette.accent
                } else {
                    Color::from_rgb8(52, 199, 89)
                },
            ));
            continue;
        }

        if ch.is_ascii_digit() || ch == '-' {
            let start = index;
            index += 1;
            while index < chars.len()
                && (chars[index].is_ascii_digit()
                    || matches!(chars[index], '.' | 'e' | 'E' | '+' | '-'))
            {
                index += 1;
            }
            segments.push((
                chars[start..index].iter().collect(),
                Color::from_rgb8(255, 149, 0),
            ));
            continue;
        }

        let remaining = chars[index..].iter().collect::<String>();
        if remaining.starts_with("true")
            || remaining.starts_with("false")
            || remaining.starts_with("null")
        {
            let token_len = if remaining.starts_with("false") { 5 } else { 4 };
            segments.push((
                chars[index..index + token_len].iter().collect(),
                Color::from_rgb8(255, 149, 0),
            ));
            index += token_len;
            continue;
        }

        let start = index;
        index += 1;
        while index < chars.len()
            && chars[index] != '"'
            && !chars[index].is_ascii_digit()
            && chars[index] != '-'
        {
            let remaining = chars[index..].iter().collect::<String>();
            if remaining.starts_with("true")
                || remaining.starts_with("false")
                || remaining.starts_with("null")
            {
                break;
            }
            index += 1;
        }
        let token = chars[start..index].iter().collect::<String>();
        let color = if token
            .chars()
            .any(|c| matches!(c, '{' | '}' | '[' | ']' | ':' | ','))
        {
            palette.dim
        } else {
            palette.text
        };
        segments.push((token, color));
    }

    segments
}

fn search_input_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let palette = Palette::for_theme(theme);
    let is_light = matches!(theme, Theme::Light);
    let focused = matches!(status, text_input::Status::Focused);
    let hovered = matches!(status, text_input::Status::Hovered);

    text_input::Style {
        background: if is_light {
            Color::from_rgb8(247, 249, 252).into()
        } else {
            Color::from_rgb8(13, 15, 19).into()
        },
        border: border::rounded(11).width(1).color(if focused {
            Color::from_rgba8(0, 122, 255, if is_light { 0.48 } else { 0.62 })
        } else if hovered {
            Color::from_rgba8(0, 122, 255, if is_light { 0.20 } else { 0.26 })
        } else if is_light {
            Color::from_rgb8(230, 234, 240)
        } else {
            palette.border
        }),
        icon: palette.muted,
        placeholder: palette.dim,
        value: palette.text,
        selection: palette.accent_soft,
    }
}

fn code_text_editor_style(theme: &Theme, status: text_editor::Status) -> text_editor::Style {
    let palette = Palette::for_theme(theme);
    let focused = matches!(status, text_editor::Status::Focused);
    text_editor::Style {
        background: palette.editor.into(),
        border: border::rounded(0).width(0).color(Color::TRANSPARENT),
        icon: palette.muted,
        placeholder: palette.dim,
        value: palette.text,
        selection: if focused {
            palette.accent_soft
        } else {
            Color::from_rgba8(142, 142, 147, 0.18)
        },
    }
}

fn icon_chip_style(theme: &Theme, selected: bool, category: &str) -> container::Style {
    let palette = Palette::for_theme(theme);
    let is_light = matches!(theme, Theme::Light);
    let category_tint = match category {
        "Format, Validate, Minify" => {
            Color::from_rgba8(0, 122, 255, if is_light { 0.10 } else { 0.16 })
        }
        "Data Converter" => Color::from_rgba8(52, 199, 89, if is_light { 0.10 } else { 0.14 }),
        "Inspect, Preview, Debug" => {
            Color::from_rgba8(90, 200, 250, if is_light { 0.10 } else { 0.14 })
        }
        "Generators" => Color::from_rgba8(255, 149, 0, if is_light { 0.11 } else { 0.14 }),
        _ => Color::from_rgba8(142, 142, 147, if is_light { 0.12 } else { 0.16 }),
    };

    container::Style {
        background: Some(
            if selected {
                palette.accent
            } else {
                category_tint
            }
            .into(),
        ),
        text_color: Some(if selected {
            Color::WHITE
        } else if is_light {
            Color::from_rgb8(48, 54, 64)
        } else {
            palette.text_soft
        }),
        border: border::rounded(7).width(1).color(if selected {
            Color::from_rgba8(255, 255, 255, 0.25)
        } else {
            palette.border
        }),
        ..Default::default()
    }
}

fn sidebar_scrollable_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let palette = Palette::for_theme(theme);
    let is_light = matches!(theme, Theme::Light);

    let idle = if is_light {
        Color::from_rgba8(60, 64, 72, 0.09)
    } else {
        Color::from_rgba8(255, 255, 255, 0.09)
    };
    let hovered = if is_light {
        Color::from_rgba8(60, 64, 72, 0.20)
    } else {
        Color::from_rgba8(255, 255, 255, 0.21)
    };
    let dragged = if is_light {
        Color::from_rgba8(60, 64, 72, 0.32)
    } else {
        Color::from_rgba8(255, 255, 255, 0.32)
    };

    let scroller_color = match status {
        scrollable::Status::Dragged { .. } => dragged,
        scrollable::Status::Hovered { .. } => hovered,
        scrollable::Status::Active => idle,
    };

    let rail = scrollable::Rail {
        background: Some(Color::TRANSPARENT.into()),
        border: border::rounded(999).width(0),
        scroller: scrollable::Scroller {
            color: scroller_color,
            border: border::rounded(999).width(0),
        },
    };

    scrollable::Style {
        container: container::Style {
            background: Some(palette.panel.into()),
            ..Default::default()
        },
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
    }
}

fn tool_button_style(theme: &Theme, selected: bool, status: button::Status) -> button::Style {
    let palette = Palette::for_theme(theme);
    let background = if selected {
        palette.accent_soft
    } else if matches!(status, button::Status::Hovered) {
        Color::from_rgba8(
            0,
            122,
            255,
            if matches!(theme, Theme::Light) {
                0.055
            } else {
                0.10
            },
        )
    } else {
        Color::TRANSPARENT
    };
    button::Style {
        background: Some(background.into()),
        text_color: if selected {
            palette.text
        } else {
            palette.text_soft
        },
        border: border::rounded(10).width(1).color(if selected {
            Color::from_rgba8(
                0,
                122,
                255,
                if matches!(theme, Theme::Light) {
                    0.28
                } else {
                    0.34
                },
            )
        } else if matches!(status, button::Status::Hovered) {
            Color::from_rgba8(
                0,
                122,
                255,
                if matches!(theme, Theme::Light) {
                    0.16
                } else {
                    0.22
                },
            )
        } else {
            Color::TRANSPARENT
        }),
        ..Default::default()
    }
}

fn primary_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let palette = Palette::for_theme(theme);
    let background = if matches!(status, button::Status::Hovered) {
        palette.accent
    } else {
        Color {
            a: 0.92,
            ..palette.accent
        }
    };
    button::Style {
        background: Some(background.into()),
        text_color: Color::WHITE,
        border: border::rounded(999),
        ..Default::default()
    }
}

fn secondary_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let palette = Palette::for_theme(theme);
    button::Style {
        background: Some(
            if matches!(status, button::Status::Hovered) {
                palette.elevated
            } else {
                palette.panel
            }
            .into(),
        ),
        text_color: palette.text,
        border: border::rounded(999).width(1).color(palette.border),
        ..Default::default()
    }
}

fn quiet_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let palette = Palette::for_theme(theme);
    button::Style {
        background: Some(
            if matches!(status, button::Status::Hovered) {
                palette.elevated
            } else {
                Color::TRANSPARENT
            }
            .into(),
        ),
        text_color: palette.muted,
        border: border::rounded(999)
            .width(1)
            .color(if matches!(status, button::Status::Hovered) {
                palette.border
            } else {
                Color::TRANSPARENT
            }),
        ..Default::default()
    }
}

fn smart_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let palette = Palette::for_theme(theme);
    button::Style {
        background: Some(
            if matches!(status, button::Status::Hovered) {
                palette.elevated
            } else {
                palette.accent_soft
            }
            .into(),
        ),
        text_color: palette.accent,
        border: border::rounded(999).width(1).color(palette.accent),
        ..Default::default()
    }
}

const SAMPLE_JSON: &str = r#"{
  "name": "Mucaa’s Toys",
  "inspired_by": "DevUtils",
  "tools": ["json", "jwt", "base64", "diff", "hash"],
  "native": true
}"#;
