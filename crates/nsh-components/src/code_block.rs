//! Quiet monospace [`CodeBlock`] with lightweight zero-dependency Monograph
//! syntax highlighting (Rust / JS / TS / JSON / Shell / CSS / YAML) and native
//! system clipboard copy, plus [`InlineCode`].

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::theme;

/// Language hint for [`CodeBlock`] syntax highlighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodeLang {
    /// Detect from the block title (e.g. `"RUST"`, `"JSON"`, `"SHELL"`), falling
    /// back to generic code highlighting.
    #[default]
    Auto,
    Plain,
    Rust,
    JsTs,
    Json,
    Shell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Plain,
    Keyword,
    TypeOrMacro,
    String,
    Number,
    Comment,
    Punct,
}

fn resolve_lang(lang: CodeLang, title: Option<&str>) -> CodeLang {
    if lang != CodeLang::Auto {
        return lang;
    }
    let Some(t) = title else {
        return CodeLang::Rust;
    };
    let up = t.to_ascii_uppercase();
    if up.contains("JSON") {
        CodeLang::Json
    } else if up.contains("SHELL") || up.contains("BASH") || up.contains("SH") || up.contains("ZSH")
    {
        CodeLang::Shell
    } else if up.contains("TS") || up.contains("JS") || up.contains("TYPESCRIPT") {
        CodeLang::JsTs
    } else if up.contains("PLAIN") || up.contains("TEXT") {
        CodeLang::Plain
    } else {
        CodeLang::Rust
    }
}

fn is_keyword(lang: CodeLang, word: &str) -> bool {
    match lang {
        CodeLang::Rust | CodeLang::Auto => matches!(
            word,
            "use" | "let" | "mut" | "fn" | "pub" | "struct" | "enum" | "impl" | "trait"
                | "for" | "in" | "while" | "loop" | "match" | "if" | "else" | "return"
                | "const" | "static" | "mod" | "async" | "await" | "move" | "true" | "false"
                | "self" | "Self" | "where" | "type" | "as" | "ref" | "crate" | "super"
        ),
        CodeLang::JsTs => matches!(
            word,
            "import" | "export" | "from" | "const" | "let" | "var" | "function" | "return"
                | "if" | "else" | "for" | "while" | "async" | "await" | "type" | "interface"
                | "true" | "false" | "null" | "undefined" | "new" | "class" | "extends"
        ),
        CodeLang::Json => matches!(word, "true" | "false" | "null"),
        CodeLang::Shell => matches!(
            word,
            "cargo" | "nsh" | "npx" | "npm" | "git" | "cd" | "ls" | "rm" | "export" | "echo"
                | "run" | "test" | "build" | "check"
        ),
        CodeLang::Plain => false,
    }
}

fn tokenize_line(line: &str, lang: CodeLang) -> Vec<(TokenKind, String)> {
    if lang == CodeLang::Plain || line.is_empty() {
        return vec![(TokenKind::Plain, line.to_owned())];
    }

    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut out: Vec<(TokenKind, String)> = Vec::new();

    let push_tok = |out: &mut Vec<(TokenKind, String)>, kind: TokenKind, slice: &str| {
        if slice.is_empty() {
            return;
        }
        if let Some((last_k, last_s)) = out.last_mut()
            && *last_k == kind
        {
            last_s.push_str(slice);
            return;
        }
        out.push((kind, slice.to_owned()));
    };

    while i < len {
        let b = bytes[i];

        // Line comments (`//` or `#` in shell)
        if (b == b'/' && i + 1 < len && bytes[i + 1] == b'/')
            || (lang == CodeLang::Shell && b == b'#')
        {
            push_tok(&mut out, TokenKind::Comment, &line[i..]);
            break;
        }

        // Rust raw string r#"..."#
        if matches!(lang, CodeLang::Rust | CodeLang::Auto)
            && b == b'r'
            && i + 2 < len
            && bytes[i + 1] == b'#'
            && bytes[i + 2] == b'"'
        {
            let start = i;
            i += 3;
            while i + 1 < len && !(bytes[i] == b'"' && bytes[i + 1] == b'#') {
                i += 1;
            }
            i = (i + 2).min(len);
            push_tok(&mut out, TokenKind::String, &line[start..i]);
            continue;
        }

        // Quoted strings ("..." or '...')
        if b == b'"' || (b == b'\'' && lang != CodeLang::Rust) {
            let quote = b;
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_tok(&mut out, TokenKind::String, &line[start..i]);
            continue;
        }

        // Hex color literal `#002FA7`
        if b == b'#' && i + 1 < len && bytes[i + 1].is_ascii_hexdigit() {
            let start = i;
            i += 1;
            while i < len && bytes[i].is_ascii_hexdigit() {
                i += 1;
            }
            push_tok(&mut out, TokenKind::Number, &line[start..i]);
            continue;
        }

        // Numeric literals
        if b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            push_tok(&mut out, TokenKind::Number, &line[start..i]);
            continue;
        }

        // Identifiers, keywords, PascalCase types, macros (`foo!`)
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric()
                    || bytes[i] == b'_'
                    || (lang == CodeLang::Shell && bytes[i] == b'-'))
            {
                i += 1;
            }
            let mut kind = if is_keyword(lang, &line[start..i]) {
                TokenKind::Keyword
            } else if bytes[start].is_ascii_uppercase() {
                TokenKind::TypeOrMacro
            } else {
                TokenKind::Plain
            };
            if i < len && bytes[i] == b'!' && matches!(lang, CodeLang::Rust | CodeLang::Auto) {
                i += 1;
                kind = TokenKind::TypeOrMacro;
            }
            push_tok(&mut out, kind, &line[start..i]);
            continue;
        }

        // Punctuation vs whitespace/UTF-8
        let ch = line[i..].chars().next().unwrap();
        let next = i + ch.len_utf8();
        let kind = if ch.is_ascii_punctuation() {
            TokenKind::Punct
        } else {
            TokenKind::Plain
        };
        push_tok(&mut out, kind, &line[i..next]);
        i = next;
    }

    out
}

/// Sunken `10px` monospace code panel with Monograph syntax highlighting and
/// native system clipboard Copy.
pub struct CodeBlock {
    code: SharedString,
    title: Option<SharedString>,
    language: CodeLang,
    copyable: bool,
}

impl CodeBlock {
    pub fn new(code: impl Into<SharedString>) -> Self {
        Self {
            code: code.into(),
            title: None,
            language: CodeLang::Auto,
            copyable: true,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn language(mut self, language: CodeLang) -> Self {
        self.language = language;
        self
    }

    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
        self
    }
}

impl IntoElement for CodeBlock {
    fn into_element(self) -> AnyElement {
        let code = self.code;
        let lang = resolve_lang(self.language, self.title.as_deref());
        let copied = signal(false);

        let mut panel = view()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_sunken)
            .border_1()
            .border_color(move || theme().colors.border);

        if self.title.is_some() || self.copyable {
            let mut bar = view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(14.0))
                .py(px(8.0))
                .border_b_1()
                .border_color(move || theme().colors.border);

            bar = if let Some(title) = self.title {
                bar.child(
                    text(title)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .letter_spacing(px(1.0))
                        .text_color(move || theme().colors.on_surface_muted),
                )
            } else {
                bar.child(view())
            };

            if self.copyable {
                let copy_src = code.clone();
                bar = bar.child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(move || theme().radii.xs)
                        .border_1()
                        .border_color(move || theme().colors.border)
                        .bg(move || theme().colors.surface_raised)
                        .cursor(Cursor::Pointer)
                        .hover(|s| s.bg(move || theme().colors.surface_hover))
                        .on_press(move || {
                            let _ = set_clipboard_text(copy_src.to_string());
                            copied.set(true);
                            spawn(async move {
                                timer(Duration::from_millis(1400)).await;
                                copied.set(false);
                            });
                        })
                        .child(
                            icon(move || if copied.get() { Lucide::Check } else { Lucide::Copy })
                                .size(px(12.0))
                                .text_color(move || theme().colors.on_surface_secondary),
                        )
                        .child(
                            text(move || {
                                if copied.get() {
                                    SharedString::new_static("已复制")
                                } else {
                                    SharedString::new_static("复制")
                                }
                            })
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().colors.on_surface_secondary),
                        ),
                );
            }

            panel = panel.child(bar);
        }

        let mut lines_col = view().flex_col().p(px(14.0)).gap(px(3.0));
        for line in code.split('\n') {
            if line.is_empty() {
                lines_col = lines_col.child(view().h(px(14.0)));
                continue;
            }
            let tokens = tokenize_line(line, lang);
            let mut line_el = text("")
                .text_size(px(12.0))
                .font_family(move || theme().typography.font_mono)
                .tabular_nums();

            for (kind, chunk) in tokens {
                line_el = line_el.child(
                    text(SharedString::from(chunk)).text_color(move || {
                        let c = theme().colors;
                        match kind {
                            TokenKind::Plain => c.on_surface,
                            TokenKind::Keyword => c.accent_text,
                            TokenKind::TypeOrMacro => c.gold,
                            TokenKind::String => c.success,
                            TokenKind::Number => c.vermilion,
                            TokenKind::Comment => c.on_surface_muted,
                            TokenKind::Punct => c.on_surface_secondary,
                        }
                    }),
                );
            }
            lines_col = lines_col.child(line_el);
        }

        panel.child(lines_col).into_element()
    }
}

/// Compact `4px` inline monospace code span.
pub struct InlineCode {
    content: SharedString,
}

impl InlineCode {
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
        }
    }
}

impl IntoElement for InlineCode {
    fn into_element(self) -> AnyElement {
        view()
            .px(px(5.0))
            .py(px(1.5))
            .rounded(move || theme().radii.xs)
            .bg(move || theme().colors.surface_sunken)
            .border_1()
            .border_color(move || theme().colors.border_subtle)
            .child(
                text(self.content)
                    .text_size(px(12.0))
                    .font_family(move || theme().typography.font_mono)
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface),
            )
            .into_element()
    }
}