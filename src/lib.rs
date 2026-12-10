#![forbid(unsafe_code)]
//! National Security Letters, 18 U.S.C. § 2709, as last amended by the
//! USA FREEDOM Act, Pub. L. 114-23 (ADR-0072, amendment 2026-12-09).
//!
//! The Federal Bureau of Investigation asks a wire or electronic
//! communication service provider, by a letter no court approves first, for
//! the subscriber information, toll billing records and electronic
//! communication transactional records in its custody or possession
//! (§ 2709(a) and (b)): who a customer is and with whom they communicated,
//! never the content. The provider may not say it was asked (§ 2709(c)),
//! and may have a court review the letter (§ 2709(d), § 3511). Section 2709
//! is in chapter 121, so 18 U.S.C. § 2713, the CLOUD Act, reaches such
//! records wherever they are kept; that reading is Xmip's, as § 2713 says
//! "possession, custody, or control" and § 2709 "custody or possession".
//! The letters of 12 U.S.C. § 3414, 15 U.S.C. §§ 1681u and 1681v and 50
//! U.S.C. § 3162 reach financial institutions and consumer reporting
//! agencies, never a communication provider as such, and are left out.
//!
//! Its duties fall on providers, never on the installation; what the Quest
//! probes is the installation's exposure, through xmip-core-report-exposure's four
//! exposure requirements, each cited here. A letter asks for no content and
//! intercepts nothing, so the wire is not asked.

use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};

/// National Security Letters.
#[derive(Clone, Copy, Debug)]
pub struct NationalSecurityLetter;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "18 U.S.C. § 2709(a) and (b); § 2713",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "18 U.S.C. § 2709(a)",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "18 U.S.C. § 2709(a) and (b)(1)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "18 U.S.C. § 2709(a) and (c)",
    },
];

impl Regulation for NationalSecurityLetter {
    fn name(&self) -> &'static str {
        "National Security Letters"
    }

    fn title(&self) -> &'static str {
        "National Security Letters, 18 U.S.C. § 2709: counterintelligence access to subscriber \
         information and toll billing and electronic communication transactional records"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
