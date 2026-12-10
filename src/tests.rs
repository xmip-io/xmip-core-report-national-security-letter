use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Regulations, Tally};

use crate::NationalSecurityLetter;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(NationalSecurityLetter))
            .expect("held"),
    );
}

#[test]
fn it_probes_the_four_exposures_and_never_the_wire() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&NationalSecurityLetter);
    assert!(
        probed
            .rows()
            .all(|row| row.citation.starts_with("18 U.S.C. § 2709")),
        "every row cites the section"
    );
    assert!(probed.requirement("Encryption in transit").is_none());
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 3,
            gap: 1,
            not_applicable: 0
        }
    );
}
