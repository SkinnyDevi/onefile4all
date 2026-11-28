use crate::registry::format::FormatRegistry;

#[derive(Clone)]
pub struct ExecutionContext {
    pub registry: FormatRegistry,
    pub quiet: bool,
}

impl ExecutionContext {
    pub fn new(registry: FormatRegistry, quiet: bool) -> Self {
        Self { registry, quiet }
    }
}
