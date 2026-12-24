use crate::{
    array_explosion::explode_module,
    builtin::{Builtin, BuiltinSet, circuitry::CircuitryBuiltins},
    comptime_elaborate::constant_fold_module,
    generation::Generators,
    sihdl_export::SIHDLExport,
    structural_synthesis::synthesize_module,
    utilities::{CompileTimeValue, PortInformation, ty_width},
    vector_normalization::vector_normalize_module,
};
use chumsky::{container::Container, error::Rich, extra::SimpleState};
use ihdl_common::{
    Coordinate,
    HybridCache,
    ast::{ModuleDeclaration, ModuleStatement},
    get_error,
    parser::{ParserState, parse_file},
    structural::StructuralModuleDeclaration,
};
use std::{cell::RefCell, collections::HashMap, path::Path, rc::Rc};

pub struct Project {
    pub cache: HybridCache,
    pub parser_state: ParserState,
    pub module_definitions: HashMap<Rc<str>, Rc<RefCell<ModuleDeclaration>>>,
    pub builtins: HashMap<Rc<str>, Box<dyn Builtin>>,
    pub port_specs: HashMap<Rc<str>, HashMap<Rc<str>, PortInformation>>,
    pub generators: Rc<Generators>
}

impl Project {
    pub fn new() -> Self {
        let mut result = Self {
            cache: HybridCache::default(),
            parser_state: SimpleState(Default::default()),
            module_definitions: HashMap::new(),
            generators: Rc::new(Generators::default()),
            builtins: HashMap::new(),
            port_specs: HashMap::new()
        };

        // Quickly just ingest all the default information on what is back drive capable or not
        // from what users can import
        result.ingest_builtins::<CircuitryBuiltins>();

        result
    }
    pub fn ingest_builtins<T: BuiltinSet>(&mut self) {
        for (path, builtin) in T::builtins() {
            self.builtins
                .insert(self.parser_state.intern(path), builtin);
        }
    }

    fn ingest_common(
        &mut self,
        res: Result<ModuleDeclaration, Vec<Rich<String, Coordinate>>>
    ) -> anyhow::Result<Rc<RefCell<ModuleDeclaration>>> {
        match res {
            Ok(x) => {
                let path = x.module_path.value.clone();
                let rc = Rc::new(RefCell::new(x));
                self.module_definitions.insert(path, Rc::clone(&rc));
                Ok(rc)
            }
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
    pub fn ingest(
        &mut self,
        path: impl AsRef<Path>
    ) -> anyhow::Result<Rc<RefCell<ModuleDeclaration>>> {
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
    ) -> anyhow::Result<Rc<RefCell<ModuleDeclaration>>> {
        let rc_path = self.parser_state.intern(path);
        // self.sources.push((rc_path, doc.to_owned()));
        self.cache.insert(rc_path, doc.to_string());
        let res = parse_file(path, &doc, &mut self.parser_state);
        self.ingest_common(res)
    }

    pub fn constant_fold_all(&mut self) {
        let values = self
            .module_definitions
            .values()
            .map(|def| Rc::clone(&def))
            .collect::<Vec<_>>();

        for def in values {
            let mut borrowed = def.borrow_mut();
            constant_fold_module(&mut borrowed, self);
        }
    }

    pub fn array_explode_all(&mut self) {
        let values = self
            .module_definitions
            .values()
            .map(|def| Rc::clone(&def))
            .collect::<Vec<_>>();
        for def in values {
            let mut borrowed = def.borrow_mut();
            explode_module(&mut borrowed, self);
        }
    }

    pub fn vector_normalize_all(&mut self) {
        let values = self
            .module_definitions
            .values()
            .map(|def| Rc::clone(&def))
            .collect::<Vec<_>>();
        for def in values {
            let mut borrowed = def.borrow_mut();
            vector_normalize_module(&mut borrowed, self);
        }
    }

    pub fn collect_port_specs(&mut self) {
        for def in self.module_definitions.values() {
            let borrowed = def.borrow();
            let mut ports = HashMap::new();
            for stmt in &borrowed.statements {
                let has_multinet = stmt.attrs.iter().any(|x| x.name.as_ref() == "multinet");
                if let ModuleStatement::PortStatement(ps) = &stmt.original {
                    let width = ty_width(&ps.ty);
                    ports.insert(
                        Rc::clone(&ps.name),
                        PortInformation {
                            width,
                            backdrive_capable: has_multinet
                        }
                    );
                }
            }
            self.port_specs
                .insert(Rc::clone(&borrowed.module_path), ports);
        }
    }

    pub fn get_port_information(
        &mut self,
        module_name: &Rc<str>,
        generics: &HashMap<Rc<str>, CompileTimeValue>
    ) -> Option<HashMap<Rc<str>, PortInformation>> {
        match self.builtins.get(module_name) {
            Some(b) => Some(b.get_ports(generics, &mut self.parser_state.0)),
            None => self.port_specs.get(module_name).cloned()
        }
    }

    pub fn synthesize_all(&mut self) {
        self.collect_port_specs();
        let values = self
            .module_definitions
            .values()
            .map(|def| Rc::clone(&def))
            .collect::<Vec<_>>();
        for def in values {
            let mut borrowed = def.borrow_mut();
            synthesize_module(&mut borrowed, self);
        }
    }

    pub fn export_all(&mut self) -> anyhow::Result<SIHDLExport> {
        let mut export: SIHDLExport = Default::default();
        for g in self.generators.iter() {
            export.modules.push((*g.generated_definition).clone())
        }
        let mut errored = false;
        for m in self.module_definitions.values() {
            let structural = StructuralModuleDeclaration::try_from(m.borrow().clone());
            match structural {
                Ok(s) => export.modules.push(s),
                Err(e) => {
                    for violation in e {
                        get_error!(
                            violation.coordinate => "Structural conversion violation!",
                            violation.coordinate => error("{}", violation.value)
                        )
                        .eprint(&mut self.cache)?;
                    }

                    errored = true;
                }
            }
        }
        if errored {
            anyhow::bail!("Structural conversion errors!");
        }

        export.cache = self.cache.clone();
        export.interner = self.parser_state.0.clone();
        Ok(export)
    }

    pub fn intern(&mut self, s: &str) -> Rc<str> {
        self.parser_state.intern(s)
    }

    pub fn generators(&self) -> Rc<Generators> {
        self.generators.clone()
    }
}
