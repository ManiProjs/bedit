use std::path::Path;

use tree_sitter::Language as TsLanguage;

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

    pub fn tree_sitter_language(&self) -> TsLanguage {
        match self {
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),

            Self::Python => tree_sitter_python::LANGUAGE.into(),

            Self::JavaScript => tree_sitter_javascript::LANGUAGE.into(),

            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),

            Self::C => tree_sitter_c::LANGUAGE.into(),

            Self::Cpp => tree_sitter_cpp::LANGUAGE.into(),

            Self::Go => tree_sitter_go::LANGUAGE.into(),
        }
    }

    pub fn query(&self) -> &'static str {
        match self {
            Self::Rust => include_str!("queries/rust.scm"),

            Self::Python => include_str!("queries/python.scm"),

            Self::JavaScript => include_str!("queries/javascript.scm"),

            Self::TypeScript => include_str!("queries/typescript.scm"),

            Self::C => include_str!("queries/c.scm"),

            Self::Cpp => include_str!("queries/cpp.scm"),

            Self::Go => include_str!("queries/go.scm"),
        }
    }
}
