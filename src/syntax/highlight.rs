use ratatui::style::Color;

#[derive(Debug, Clone)]
pub enum Highlight {
    Keyword,
    Function,
    Variable,
    Type,
    String,
    Comment,
    Number,
}

impl Highlight {
    pub fn color(&self) -> Color {
        match self {
            Self::Keyword => Color::Blue,

            Self::Function => Color::Cyan,

            Self::Variable => Color::White,

            Self::Type => Color::Yellow,

            Self::String => Color::Green,

            Self::Comment => Color::DarkGray,

            Self::Number => Color::Magenta,
        }
    }

    pub fn from_capture(capture: &str) -> Self {
        match capture {
            "keyword" => Self::Keyword,

            "function" => Self::Function,

            "variable" => Self::Variable,

            "type" => Self::Type,

            "string" => Self::String,

            "comment" => Self::Comment,

            "number" => Self::Number,

            _ => Self::Variable,
        }
    }
}
