use crate::{
    ast::{Node, NodeData},
    builtin::BuiltinSet,
    elaboration::elaborate,
    lexer::Coordinate,
    local_lowerer::LocalLoweringContext,
    module::Module,
    parser::{ParserState, parse_file},
    world_builder::BaseWorld,
};
use ariadne::{Cache, Color, Config, IndexType, Label, Report, ReportKind, Source};
use blotter_lib::{World, WorldType};
use chumsky::extra::SimpleState;
use ptree::{TreeBuilder, print_tree};
use std::{
    collections::{HashMap, HashSet},
    fmt::{Debug, Display},
    fs,
    io,
    marker::PhantomData,
    path::Path,
    rc::Rc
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
pub struct Project<C: BaseWorld> {
    pub parser_state: ParserState,
    pub module_definitions: HashMap<Rc<str>, Rc<Node>>,
    pub in_progress: HashSet<Rc<str>>,
    pub cache: HybridCache, // We have to do templates and what not here
    pub modules: HashMap<Rc<str>, Rc<Module<C>>>,
    d: PhantomData<C>
}

#[derive(Debug, Clone, Copy)]
pub enum ModuleImportError {
    ModuleNotFound,
    CircularDependency
}

pub struct CircularDependency {
    pub name: Rc<str>,
    pub import_path: Vec<Coordinate>
}

impl<C: BaseWorld> Project<C> {
    pub fn new() -> Self {
        Self {
            parser_state: SimpleState(Default::default()),
            module_definitions: HashMap::new(),
            in_progress: Default::default(),
            cache: HybridCache::default(),
            modules: Default::default(),
            d: PhantomData
        }
    }

    pub fn add_builtins<B: BuiltinSet<C>>(&mut self) {
        for b in B::create() {
            self.modules.insert(
                self.parser_state.intern(b.path()),
                Rc::new(Module::Builtin(b))
            );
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
                    self.module_definitions.insert(path.clone(), Rc::new(x));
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
                    self.module_definitions.insert(path.clone(), Rc::new(x));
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

    pub fn dump_all(&mut self) {
        let mut tree = TreeBuilder::new("Project".to_string());
        for module in self.module_definitions.values() {
            module.build_tree(&mut tree)
        }
        print_tree(&tree.build()).unwrap();
    }

    // The reason for the weird interface is to bubble up all circular imports such that they can
    // have notes on exactly where they were imported in the stream
    pub(crate) fn resolve_module(
        &mut self,
        name: Rc<str>
    ) -> (
        Result<Rc<Module<C>>, ModuleImportError>,
        Vec<CircularDependency>
    ) {
        if let Some(result) = self.modules.get(&name) {
            return (Ok(result.clone()), Vec::new());
        }
        if !self.module_definitions.contains_key(&name) {
            return (Err(ModuleImportError::ModuleNotFound), Vec::new());
        }

        if self.in_progress.contains(&name) {
            return (Err(ModuleImportError::CircularDependency), Vec::new());
        }
        self.in_progress.insert(name.clone());
        let (res, circ_deps) = LocalLoweringContext::lower(
            self,
            Rc::clone(self.module_definitions.get(&name).unwrap()),
            Rc::clone(&name)
        );
        self.modules.insert(name.clone(), Rc::clone(&res));
        self.in_progress.remove(&name);
        (Ok(res), circ_deps)
    }

    pub fn logically_lower_module(&mut self, name: Rc<str>) -> Result<(), ModuleImportError> {
        let (res, _) = self.resolve_module(name);
        match res {
            Ok(_) => Ok(()),
            Err(e) => Err(e)
        }
    }

    pub fn dump_lowered_modules(&self) {
        for (k, v) in self
            .modules
            .iter()
            .filter(|(_, v)| matches!(v.as_ref(), Module::Structural(_)))
        {
            println!("{k}");
            v.dump();
        }
    }

    pub fn elaborate_module(
        &mut self,
        name: Rc<str>,
        to: WorldType
    ) -> Result<World<C>, ModuleImportError> {
        let (res, _) = self.resolve_module(name);
        match res {
            Ok(m) => Ok(elaborate(self, m, to)),
            Err(e) => Err(e)
        }
    }
}
