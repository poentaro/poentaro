use crate::compiler::types::{Decoration, MeasureBlock};

/// One section on a page, as Screen view's page-turn buttons and page
/// picker name it (`page_sections`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageSection {
    /// The label, numbered by occurrence when the sequence repeats it
    /// (`Chorus₂`), with an ellipsis before it when the section began on an
    /// earlier page and after it when it goes on to a later one.
    pub text: String,
    /// Whether the section's first measure is on this page.
    pub starts_on_page: bool,
}

/// Each page's sections, in order, as the page-turn buttons and page picker
/// name them. An ellipsis before a label marks a section that
/// started on an earlier page, and one after it a section that goes on to a
/// later page, so `…Intro…` is the middle of the intro. A section the
/// sequence plays more than once is numbered by occurrence, `Chorus₁`,
/// `Chorus₂`, so a jump lands on the one meant. Measures before the first
/// section label belong to no section, so they add nothing.
pub(crate) fn page_sections(page_systems: &[Vec<Vec<MeasureBlock>>]) -> Vec<Vec<PageSection>> {
    let runs = number_repeats(section_runs(page_systems));
    (0..page_systems.len())
        .map(|page| {
            runs.iter()
                .filter(|run| run.first_page <= page && page <= run.last_page)
                .map(|run| PageSection {
                    text: format!(
                        "{}{}{}",
                        if run.first_page < page { "…" } else { "" },
                        run.label,
                        if run.last_page > page { "…" } else { "" },
                    ),
                    starts_on_page: run.first_page == page,
                })
                .collect()
        })
        .collect()
}

/// One section's stretch of measures, from its label up to the next label.
struct SectionRun {
    label: String,
    first_page: usize,
    last_page: usize,
}

fn section_runs(page_systems: &[Vec<Vec<MeasureBlock>>]) -> Vec<SectionRun> {
    let measures = page_systems.iter().enumerate().flat_map(|(page, systems)| {
        systems
            .iter()
            .flatten()
            .map(move |block| (page, section_label(block)))
    });
    measures.fold(Vec::new(), |mut runs: Vec<SectionRun>, (page, label)| {
        match (label, runs.last_mut()) {
            (Some(label), _) => runs.push(SectionRun {
                label: label.to_owned(),
                first_page: page,
                last_page: page,
            }),
            (None, Some(run)) => run.last_page = page,
            (None, None) => {}
        }
        runs
    })
}

/// `runs` with a subscript occurrence number on every label that appears
/// more than once.
fn number_repeats(runs: Vec<SectionRun>) -> Vec<SectionRun> {
    let labels = crate::occurrence::number_repeats(runs.iter().map(|run| run.label.as_str()));
    runs.into_iter()
        .zip(labels)
        .map(|(run, label)| SectionRun { label, ..run })
        .collect()
}

/// The section label a measure starts, if any.
fn section_label(block: &MeasureBlock) -> Option<&str> {
    block
        .decorations
        .iter()
        .find_map(|decoration| match decoration {
            Decoration::DirectiveLine { label, .. } => label.as_deref(),
        })
}
