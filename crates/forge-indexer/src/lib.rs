pub mod extractors;
pub mod reference;
pub mod scope;
pub mod symbol;

use forge_core::{Diagnostic, Import, Reference, Symbol};
use forge_parser::ParsedFile;

#[derive(Debug, Clone, Default)]
pub struct ExtractionResult {
    pub symbols: Vec<Symbol>,
    pub imports: Vec<Import>,
    pub references: Vec<Reference>,
    pub diagnostics: Vec<Diagnostic>,
}

pub trait SymbolExtractor {
    fn extract(&self, file: &ParsedFile) -> ExtractionResult;
}

pub fn extractor_for(language: forge_core::Language) -> Box<dyn SymbolExtractor + Send + Sync> {
    match language {
        forge_core::Language::Rust => Box::new(extractors::rust::RustExtractor),
        forge_core::Language::C => Box::new(extractors::c::CExtractor),
        forge_core::Language::Cpp => Box::new(extractors::cpp::CppExtractor),
        forge_core::Language::Java => Box::new(extractors::java::JavaExtractor),
        _ => Box::new(extractors::generic::GenericExtractor),
    }
}
