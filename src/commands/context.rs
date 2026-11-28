use crate::registry::format::FormatRegistry;

pub struct ExecutionContext {
    pub registry: FormatRegistry,
    pub quiet: bool,
}
