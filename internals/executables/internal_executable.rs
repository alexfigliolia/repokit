use dyn_clone::{DynClone, clone_trait_object};

use crate::{
    executables::internal_executable_definition::InternalExecutableDefinition,
    internal_commands::{help::Help, internal_registry::InternalRegistry},
};

pub trait InternalExecutable: DynClone {
    fn run(&self, args: Vec<String>, internals: &InternalRegistry);
    fn get_definition(&self) -> &InternalExecutableDefinition;

    fn help(&self) {
        Help::log_internal_command(self.get_definition());
    }
}

clone_trait_object!(InternalExecutable);
