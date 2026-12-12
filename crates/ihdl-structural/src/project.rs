use crate::parser::{Node, NodeData, ParserState, parse_file};
use ariadne::{
    Cache,
    Color,
    Config,
    IndexType,
    Label,
    Report,
    ReportKind,
    Source};
use chumsky::extra::SimpleState;
use std::{
    collections::HashMap,
    fmt::{Debug, Display},
    fs,
    io,
    path::Path,
    rc::Rc,
};

#[derive(Default)]
pub struct HybridCache {
    files: HashMap<Rc<str>, Source<String>>
}

impl HybridCache {
    pub fn insert(&mut self, id: Rc<str>, src: impl Into<String>) {
        self.files.insert(id, Source::from(src.into()));
    }
}

impl Cache<Rc<str>> for HybridCache {
    type Storage = String;

    fn fetch(&mut self, id: &Rc<str>) -> Result<&Source<Self::Storage>, impl Debug> {
        use std::collections::hash_map::Entry;
        match self.files.entry(Rc::clone(id)) {
            Entry::Occupied(entry) => Ok(entry.into_mut()),
            Entry::Vacant(entry) => {
                let contents = fs::read_to_string(&**id)?;
                Ok::<_, io::Error>(entry.insert(Source::from(contents)))
            }
        }
    }

    fn display<'a>(&self, id: &'a Rc<str>) -> Option<impl Display + 'a> {
        Some(id)
    }
}
pub struct Project {
    pub parser_state: ParserState,
    pub module_definitions: HashMap<Rc<str>, Node>,
    // pub sources: Vec<(Rc<str>, String)>,
    pub cache: HybridCache
}

impl Project {
    pub fn new() -> Self {
        Self {
            parser_state: SimpleState(Default::default()),
            module_definitions: HashMap::new(),
            cache: HybridCache::default()
        }
    }

    // This outputs the module name for the path
    pub fn ingest(&mut self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let filename = path.as_ref();
        let filename_str = match filename.to_str() {
            Some(s) => s,
            None => anyhow::bail!("Cannot convert path to filename")
        };
        let doc = std::fs::read_to_string(filename)?;
        let res = parse_file(filename_str, &doc, &mut self.parser_state);
        match res {
            Ok(x) => match &x {
                Node {
                    coordinate: _,
                    data: NodeData::ModuleDeclaration { path, .. }
                } => {
                    self.module_definitions.insert(path.clone(), x);
                    Ok(())
                }
                // Anything else would be an error
                _ => anyhow::bail!("Cannot parse module")
            },

            Err(e) => {
                for err in e {
                    let range = err.span();
                    Report::build(ReportKind::Error, range.clone())
                        .with_config(Config::new().with_index_type(IndexType::Byte))
                        .with_message(err.to_string())
                        .with_label(
                            Label::new(range.clone())
                                .with_message(err.reason().to_string())
                                .with_color(Color::Red)
                        )
                        .finish()
                        .eprint(&mut self.cache)?;
                }
                Ok(())
            }
        }
    }

    pub fn ingest_builtin(&mut self, path: &str, doc: &str) -> anyhow::Result<()> {
        let rc_path = self.parser_state.intern(path);
        // self.sources.push((rc_path, doc.to_owned()));
        self.cache.insert(rc_path, doc.to_string());
        let res = parse_file(path, &doc, &mut self.parser_state);
        match res {
            Ok(x) => match &x {
                Node {
                    coordinate: _,
                    data: NodeData::ModuleDeclaration { path, statements }
                } => {
                    self.module_definitions.insert(path.clone(), x);
                    Ok(())
                }
                // Anything else would be an error
                _ => anyhow::bail!("Cannot parse module")
            },

            Err(e) => {
                for err in e {
                    let range = err.span();
                    Report::build(ReportKind::Error, range.clone())
                        .with_config(Config::new().with_index_type(IndexType::Byte))
                        .with_message(err.to_string())
                        .with_label(
                            Label::new(range.clone())
                                .with_message(err.reason().to_string())
                                .with_color(Color::Red)
                        )
                        .finish()
                        .eprint(&mut self.cache)?;
                }
                Ok(())
            }
        }
    }
}
