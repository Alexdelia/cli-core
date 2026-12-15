mod diagnostic_window;
#[cfg(test)]
mod diagnostic_window_test;
mod report_config;
#[cfg(test)]
mod report_config_test;
mod report_diagnostic;
#[cfg(test)]
mod report_diagnostic_test;
mod report_document;
#[cfg(test)]
mod report_document_test;
mod report_entry;
mod report_outcome;
mod report_window;

pub use diagnostic_window::{DiagnosticSelection, DiagnosticWindow};
pub use report_config::{DEFAULT_DIAGNOSTIC_LIMIT, ReportConfig};
pub use report_diagnostic::ReportDiagnostic;
pub use report_document::ReportDocument;
pub use report_entry::ReportEntry;
pub use report_outcome::ReportOutcome;
pub use report_window::WindowedList;
