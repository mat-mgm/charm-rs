use serde::{Deserialize, Serialize};

/// Terminal Markdown rendering style presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Dark,
    Light,
    DraculaDark,
    TokyoNight,
    Ascii,
    Notty,
}

impl Style {
    pub fn config(self) -> crate::Result<StyleConfig> {
        let json = match self {
            Style::Dark => include_str!("../styles/dark.json"),
            Style::Light => include_str!("../styles/light.json"),
            Style::DraculaDark => include_str!("../styles/dracula.json"),
            Style::TokyoNight => include_str!("../styles/tokyo-night.json"),
            Style::Ascii => include_str!("../styles/ascii.json"),
            Style::Notty => include_str!("../styles/notty.json"),
        };
        Ok(serde_json::from_str(json)?)
    }
}

fn is_zero_uint(v: &u32) -> bool {
    *v == 0
}

/// Colours and text-decoration overrides for a single Markdown element.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StylePrimitive {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_suffix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underline: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lower: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub italic: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crossed_out: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faint: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conceal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inverse: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blink: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

/// Block-level style adds indentation and margin on top of primitive.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleBlock {
    #[serde(flatten)]
    pub base: StylePrimitive,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indent: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indent_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<u32>,
}

/// List style: block + level_indent.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleList {
    #[serde(flatten)]
    pub block: StyleBlock,
    #[serde(default, skip_serializing_if = "is_zero_uint")]
    pub level_indent: u32,
}

/// Task-list item style.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleTask {
    #[serde(flatten)]
    pub base: StylePrimitive,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticked: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unticked: Option<String>,
}

/// Table style.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleTable {
    #[serde(flatten)]
    pub block: StyleBlock,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub center_separator: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_separator: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_separator: Option<String>,
}

/// Chroma per-token overrides for fenced code blocks.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Chroma {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_preproc: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword_reserved: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword_namespace: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword_type: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub punctuation: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_builtin: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_tag: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_attribute: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_class: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_constant: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_decorator: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_exception: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_function: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_other: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub literal: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub literal_number: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub literal_date: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub literal_string: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub literal_string_escape: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic_deleted: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic_emph: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic_inserted: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic_strong: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic_subheading: Option<StylePrimitive>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<StylePrimitive>,
}

/// Code-block style (block + optional theme + chroma tokens).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleCodeBlock {
    #[serde(flatten)]
    pub block: StyleBlock,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chroma: Option<Chroma>,
}

/// Top-level stylesheet.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleConfig {
    #[serde(default)]
    pub document: StyleBlock,
    #[serde(default)]
    pub block_quote: StyleBlock,
    #[serde(default)]
    pub paragraph: StyleBlock,
    #[serde(default)]
    pub list: StyleList,

    #[serde(default)]
    pub heading: StyleBlock,
    #[serde(default)]
    pub h1: StyleBlock,
    #[serde(default)]
    pub h2: StyleBlock,
    #[serde(default)]
    pub h3: StyleBlock,
    #[serde(default)]
    pub h4: StyleBlock,
    #[serde(default)]
    pub h5: StyleBlock,
    #[serde(default)]
    pub h6: StyleBlock,

    #[serde(default)]
    pub text: StylePrimitive,
    #[serde(default)]
    pub strikethrough: StylePrimitive,
    #[serde(default)]
    pub emph: StylePrimitive,
    #[serde(default)]
    pub strong: StylePrimitive,
    #[serde(rename = "hr", default)]
    pub horizontal_rule: StylePrimitive,

    #[serde(default)]
    pub item: StylePrimitive,
    #[serde(default)]
    pub enumeration: StylePrimitive,
    #[serde(default)]
    pub task: StyleTask,

    #[serde(default)]
    pub link: StylePrimitive,
    #[serde(default)]
    pub link_text: StylePrimitive,

    #[serde(default)]
    pub image: StylePrimitive,
    #[serde(default)]
    pub image_text: StylePrimitive,

    #[serde(default)]
    pub code: StyleBlock,
    #[serde(default)]
    pub code_block: StyleCodeBlock,

    #[serde(default)]
    pub table: StyleTable,

    #[serde(default)]
    pub definition_list: StyleBlock,
    #[serde(default)]
    pub definition_term: StylePrimitive,
    #[serde(default)]
    pub definition_description: StylePrimitive,

    #[serde(default)]
    pub html_block: StyleBlock,
    #[serde(default)]
    pub html_span: StyleBlock,
}

impl StylePrimitive {
    /// Cascade: child overrides parent where child has Some value.
    pub fn cascade(parent: &Self, child: &Self) -> Self {
        Self {
            block_prefix: child
                .block_prefix
                .clone()
                .or_else(|| parent.block_prefix.clone()),
            block_suffix: child
                .block_suffix
                .clone()
                .or_else(|| parent.block_suffix.clone()),
            prefix: child.prefix.clone().or_else(|| parent.prefix.clone()),
            suffix: child.suffix.clone().or_else(|| parent.suffix.clone()),
            color: child.color.clone().or_else(|| parent.color.clone()),
            background_color: child
                .background_color
                .clone()
                .or_else(|| parent.background_color.clone()),
            underline: child.underline.or(parent.underline),
            bold: child.bold.or(parent.bold),
            upper: child.upper.or(parent.upper),
            lower: child.lower.or(parent.lower),
            title: child.title.or(parent.title),
            italic: child.italic.or(parent.italic),
            crossed_out: child.crossed_out.or(parent.crossed_out),
            faint: child.faint.or(parent.faint),
            conceal: child.conceal.or(parent.conceal),
            inverse: child.inverse.or(parent.inverse),
            blink: child.blink.or(parent.blink),
            format: child.format.clone().or_else(|| parent.format.clone()),
        }
    }
}

impl StyleBlock {
    pub fn cascade(parent: &Self, child: &Self) -> Self {
        Self {
            base: StylePrimitive::cascade(&parent.base, &child.base),
            indent: child.indent.or(parent.indent),
            indent_token: child
                .indent_token
                .clone()
                .or_else(|| parent.indent_token.clone()),
            margin: child.margin.or(parent.margin),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_styles_deserialise() {
        for style in [
            Style::Dark,
            Style::Light,
            Style::DraculaDark,
            Style::TokyoNight,
            Style::Ascii,
            Style::Notty,
        ] {
            style
                .config()
                .unwrap_or_else(|e| panic!("{style:?} failed: {e}"));
        }
    }

    #[test]
    fn dracula_heading_color() {
        let cfg = Style::DraculaDark.config().unwrap();
        assert_eq!(cfg.heading.base.color.as_deref(), Some("#bd93f9"));
    }
}
