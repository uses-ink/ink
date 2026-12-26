use model::Filed;

use super::Press;

impl Press {
    /// The most bytes what is filed of the files may take.
    pub(super) fn filing(&self) -> usize {
        usize::try_from(Filed::room(self.max_report.0)).unwrap_or(usize::MAX)
    }

    /// The first of a report, as much as is asked for.
    pub(super) fn cut(&self, mut report: String) -> String {
        let most = report.floor_char_boundary(self.max_report.bytes());
        if most < report.len() {
            // Whole lines, or a colour or a link would go on after it.
            report.truncate(report.get(..most).and_then(|text| text.rfind('\n')).unwrap_or_default());
            report.push_str("\nand more, too much to show\n");
        }
        report
    }
}
