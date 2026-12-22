use ihdl_common::{
    HybridCache,
    parser::Interner,
    pretty::PrettyPrint,
    structural::StructuralModuleDeclaration,
};
use std::{fs::File, io::Write, path::Path, rc::Rc};
use zip::{CompressionMethod, write::SimpleFileOptions};

// This contains everything exported from infinity HDL that can then be fed into the structural side
#[derive(Clone, Default)]
pub struct SIHDLExport {
    pub cache: HybridCache,
    pub interner: Interner,
    pub modules: Vec<StructuralModuleDeclaration>
}

fn module_path_to_path(mod_path: &Rc<str>) -> impl AsRef<Path> + ToString {
    mod_path
        .as_ref()
        .replace('.', std::path::MAIN_SEPARATOR_STR)
        + ".sihdl"
}

impl SIHDLExport {
    pub fn write_dir(&self, dir: impl AsRef<Path>) -> anyhow::Result<()> {
        let base = dir.as_ref();
        for module in &self.modules {
            let path = module_path_to_path(&module.module_path);
            let full_path = base.join(path);
            std::fs::create_dir_all(full_path.parent().unwrap())?;
            std::fs::write(full_path, module.render())?;
        }
        Ok(())
    }

    pub fn write_zip(&self, zip: impl AsRef<Path>) -> anyhow::Result<()> {
        let file = File::create(zip)?;
        let mut zip = zip::ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        for module in &self.modules {
            let name = module_path_to_path(&module.module_path);
            zip.start_file(name, options)?;
            zip.write_all(module.render().as_bytes())?;
        }
        zip.finish()?;
        Ok(())
    }

    pub fn dump_all(&self) {
        for module in &self.modules {
            let name = module_path_to_path(&module.module_path).to_string();
            println!("|======== BEGIN: {} ========|", name);
            println!("{}", module.render());
            println!("\n\n\n\n");
        }
    }
}
