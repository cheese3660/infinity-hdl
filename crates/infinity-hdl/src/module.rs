use ihdl_common::{ast::ModuleDeclaration, structural::StructuralModuleDeclaration};
use std::rc::Rc;

pub struct UserDefinedModule {
    pub original_definition: Rc<ModuleDeclaration>,
    pub lowered_definition: Box<StructuralModuleDeclaration>
}

// We will need these at some point because yeah
pub struct GeneratedModule {
    // How does this get its coordinates -- probably from the first invocation that generated it
    pub generated_definition: Box<StructuralModuleDeclaration>
}

impl GeneratedModule {
    pub fn path(&self) -> &Rc<str> {
        &self.generated_definition.module_path
    }
}
