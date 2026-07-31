use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub enum Language {
    Rust,
    Python,
    JavaScript,
    TypeScript,
    C,
    Cpp,
    Go,
}

impl Language {
    pub fn from_path(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "rs" => Some(Self::Rust),

            "py" => Some(Self::Python),

            "js" => Some(Self::JavaScript),

            "ts" | "tsx" => Some(Self::TypeScript),

            "c" | "h" => Some(Self::C),

            "cpp" | "hpp" | "cc" => Some(Self::Cpp),

            "go" => Some(Self::Go),

            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::Go => "Go",
        }
    }
}
