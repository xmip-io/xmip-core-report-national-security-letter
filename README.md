# xmip-core-report-national-security-letter

National Security Letters, as the Regulation Quest probes it (ADR-0072,
amendment 2026-12-09). National Security Letters, 18 U.S.C. § 2709:
subscriber information and transactional records, never content, asked by
the Federal Bureau of Investigation without a court: the installation's
exposure, the four requirements of `xmip-core-report-exposure`, each cited
here. A letter intercepts nothing, so the wire is not asked.

| Item | What it is |
| --- | --- |
| `NationalSecurityLetter` | The `report::Regulation`, offered on every surface as `National Security Letters`, its requirements in order |
| `tests.rs` | Every state of every probe, and every word the regulation says held to ADR-0072 clause 8 (`report::fixture::held_to_its_words`) |

Each requirement, its citation and what its probe finds is tabled once, in
ADR-0072's amendment of 2026-12-09; the text read, and when, is in
`src/lib.rs`. A finding is evidence, a gap or not applicable, never a
verdict: whether an installation meets the regulation is its owner's legal
judgment.

`xmip-core-operate` composes it among the regulations every surface offers,
the Regulation Report's choices (`reports::regulations()`); nothing else
names it.

`architecture.toml` carries the maturity.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
