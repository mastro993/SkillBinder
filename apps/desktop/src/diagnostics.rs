//! Rune's structured diagnostics enter the log through the `log` bridge (ADR 0048): each becomes a
//! `ui` line whose target names its subsystem. What Rune prints to stderr stays there.

use rune::{Diagnostic, DiagnosticSeverity};

/// Sends every Rune diagnostic to the log from now on. The hook only formats one record for the
/// bridge, whose writer runs on its own thread, so it neither blocks nor calls back into Rune.
pub(crate) fn forward() {
    rune::on_diagnostic(|diagnostic| {
        let record = Record::of(diagnostic);
        log::log!(target: &record.target, record.level, "{}", record.text);
    });
}

/// One diagnostic as a `log` record.
#[derive(Debug, PartialEq, Eq)]
struct Record {
    /// `rune::<subsystem>`.
    target: String,
    level: log::Level,
    /// `<code>: <message>`, and the window's key when the diagnostic names one.
    text: String,
}

impl Record {
    fn of(diagnostic: &Diagnostic) -> Self {
        let level = match diagnostic.severity() {
            DiagnosticSeverity::Degraded => log::Level::Warn,
            _ => log::Level::Error,
        };
        let mut text = format!("{}: {}", diagnostic.code(), diagnostic.message());
        if let Some(window) = diagnostic.window() {
            text = format!("{text} (window {window})");
        }
        Self {
            target: format!("rune::{}", diagnostic.subsystem().as_str()),
            level,
            text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Record;
    use rune::{DiagnosticCode, DiagnosticSeverity, DiagnosticSubsystem, diagnostic};

    #[test]
    fn a_diagnostic_is_a_record_named_for_its_subsystem_at_its_severity() {
        let (sink, records) = std::sync::mpsc::channel();
        let _tap = rune::tap_diagnostics(move |diagnostic| {
            let _ = sink.send(Record::of(diagnostic));
        });
        let gpu = DiagnosticSubsystem::Gpu;
        let lost = DiagnosticCode::GpuDeviceLost;
        diagnostic::emit(
            gpu,
            DiagnosticSeverity::Error,
            lost,
            Some("main"),
            "device lost",
        );
        diagnostic::emit(
            gpu,
            DiagnosticSeverity::Degraded,
            lost,
            None,
            "software adapter",
        );
        let records: Vec<Record> = records.try_iter().collect();
        assert_eq!(
            records,
            [
                Record {
                    target: "rune::gpu".to_owned(),
                    level: log::Level::Error,
                    text: "gpu_device_lost: device lost (window main)".to_owned(),
                },
                Record {
                    target: "rune::gpu".to_owned(),
                    level: log::Level::Warn,
                    text: "gpu_device_lost: software adapter".to_owned(),
                },
            ]
        );
    }
}
