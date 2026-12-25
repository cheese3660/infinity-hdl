use crate::{
    builtin::BuiltinSet,
    elaboration::elaborate,
    local_lowerer::LocalLoweringContext,
    module::Module,
    project_config::ProjectConfig,
    world_builder::BaseWorld,
};
use blotter_lib::{World, WorldType};
use chumsky::{error::Rich, extra::SimpleState};
use ihdl_common::{
    Coordinate,
    HybridCache,
    ast::ModuleDeclaration,
    get_error,
    parser::{ParserState, parse_file},
    ptree::ToPTree,
    structural::StructuralModuleDeclaration,
};
use ptree::{TreeBuilder, print_tree};
use std::{
    collections::{HashMap, HashSet},
    fmt::Debug,
    marker::PhantomData,
    path::Path,
    rc::Rc
};

// And now time to start breaking everything again
pub struct Project<C: BaseWorld> {
    pub parser_state: ParserState,
    pub module_definitions: HashMap<Rc<str>, Rc<StructuralModuleDeclaration>>,
    pub in_progress: HashSet<Rc<str>>,
    pub cache: HybridCache, // We have to do templates and what not here
    pub modules: HashMap<Rc<str>, Rc<Module<C>>>,
    pub config: ProjectConfig,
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
            config: ProjectConfig::default(),
            d: PhantomData
        }
    }

    pub fn set_flag(&mut self, flag: &str) {
        self.config.enable(flag);
    }

    pub fn set_all_flags(&mut self, flags: &HashSet<String>) {
        for f in flags.iter() {
            self.config.enable(f);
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

    fn ingest_common(
        &mut self,
        res: Result<ModuleDeclaration, Vec<Rich<String, Coordinate>>>
    ) -> anyhow::Result<Rc<StructuralModuleDeclaration>> {
        match res {
            Ok(x) => match StructuralModuleDeclaration::try_from(x) {
                Ok(m) => {
                    let rc = Rc::new(m);
                    self.module_definitions
                        .insert(rc.value.module_path.value.clone(), Rc::clone(&rc));
                    Ok(rc)
                }
                Err(e) => {
                    for err in e {
                        get_error!(err.coordinate => "Structural violation!", err.coordinate => error("{}",err.value)).eprint(&mut self.cache)?;
                    }
                    anyhow::bail!("Module is not a valid structural module!");
                }
            },
            Err(e) => {
                for err in e {
                    let range = err.span();
                    get_error!(range => ("{}",err.to_string()),
                        range => error("{}", err.reason().to_string())
                    )
                    .eprint(&mut self.cache)?;
                }
                anyhow::bail!("Could not parse module")
            }
        }
    }

    pub fn ingest_exported(&mut self, exported: StructuralModuleDeclaration) {
        let rc = Rc::new(exported);
        self.module_definitions
            .insert(rc.value.module_path.value.clone(), rc);
    }

    // This outputs the module name for the path
    pub fn ingest(
        &mut self,
        path: impl AsRef<Path>
    ) -> anyhow::Result<Rc<StructuralModuleDeclaration>> {
        let filename = path.as_ref();
        let filename_str = match filename.to_str() {
            Some(s) => s,
            None => anyhow::bail!("Cannot convert path to filename")
        };
        let doc = std::fs::read_to_string(filename)?;

        let res = parse_file(filename_str, &doc, &mut self.parser_state);
        self.ingest_common(res)
    }

    pub fn ingest_builtin(
        &mut self,
        path: &str,
        doc: &str
    ) -> anyhow::Result<Rc<StructuralModuleDeclaration>> {
        let rc_path = self.parser_state.intern(path);
        // self.sources.push((rc_path, doc.to_owned()));
        self.cache.insert(rc_path, doc.to_string());
        let res = parse_file(path, &doc, &mut self.parser_state);
        self.ingest_common(res)
    }

    pub fn dump_all(&mut self) {
        let mut tree = TreeBuilder::new("Project".to_string());
        for module in self.module_definitions.values() {
            module.build_node(&mut tree);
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
