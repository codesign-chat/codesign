pub mod filter_bar;
pub mod pagination;
pub mod progress_bar;
pub mod stepper;

use crate::registry::plugin::ComponentPlugin;
use std::sync::Arc;

pub fn dashboard_plugins() -> Vec<Arc<dyn ComponentPlugin>> {
    vec![
        Arc::new(pagination::PaginationPlugin),
        Arc::new(stepper::StepperPlugin),
        Arc::new(filter_bar::FilterBarPlugin),
        Arc::new(progress_bar::ProgressBarPlugin),
    ]
}
