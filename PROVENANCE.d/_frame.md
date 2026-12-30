# Provenance

Every citation needs a source, locator and read value (`direct`, `via` or `none`).
Write `missing` for a locator that was not read. Before a task uses a source, it adds a row here
(title, address, date, sha256 of the fetched file, terms, what is used).

## Constants of the first version (`spec/constants.tsv`)

Used from each source: numbers and the names of quantities, with a citation. No text is copied.
The planner of the ricemath astronomy libraries read these documents on 2026-12-24. The task EDL-SETTINGS-AND-CONFIG-TEXT-RS read each constant again in the fetched file on 2026-12-25 (read: direct).

| Source | Address | What is used |
|---|---|---|
| CODATA 2022 adjustment (Mohr, Newell, Taylor, Tiesinga 2024) | https://arxiv.org/abs/2409.03787 | G, c, h, k, e, Stefan-Boltzmann constant, proton, electron and atomic mass constants, Thomson cross section (Tables XXXII, XXXIII) |
| IAU 2015 Resolution B3 (Prsa et al. 2016) | https://arxiv.org/abs/1605.09788 | nominal solar mass parameter, luminosity and radius (Table 1); parsec (Section 5) |
| IAU 2015 Resolution B3, text (Mamajek et al. 2015) | https://arxiv.org/abs/1510.07674 | astronomical unit (Endnote 4); mass in kilograms from the mass parameter (Recommendations 4 and 5) |
| IAU 2015 Resolution B2 (Mamajek et al. 2015) | https://arxiv.org/abs/1510.06262 | zero point luminosity of the bolometric magnitude scale (Eq. 1) |
| Rots et al. 2015, time coordinates in FITS | https://arxiv.org/abs/1409.7583 | Julian year of 365.25 days of 86400 s |
<!-- parts -->

## Planner records (`spec/calibrations/*.md`)

The records name their sources. A record is not a value of the library until a task reads its source again,
see `spec/calibrations/README.md`.

## Fetched documents (`docs/sources/`)

Fetched by the input service on 2026-12-25. The folder has the documents that may be republished: the CODATA paper (CC BY 4.0) and the reports of NASA and NACA. Four arXiv papers have the arXiv non-exclusive distribution licence, which does not permit that. They were read, their address and sha256 are in the table, and their files are not in this repository.

| Title | Address | Date | sha256 | Terms | Used |
|---|---|---|---|---|---|
| CODATA 2022 recommended values | https://arxiv.org/pdf/2409.03787 | 2026-12-25 | e28b75e78eb78978772f8bd7fb61735e62c9f7532e25d77afaf8183321c8d1a5 | CC BY 4.0 (arXiv record) | Tables XXXII and XXXIII |
| IAU 2015 Resolution B3 | https://arxiv.org/pdf/1605.09788 | 2026-12-25 | 2b7bcd88a5169f3a18caae9326f3c51905721cd3b7c034d1de45f7b85d6f4a99 | arXiv non-exclusive licence; file not in this repository | Table 1, Section 5 |
| IAU 2015 Resolution B2 | https://arxiv.org/pdf/1510.06262 | 2026-12-25 | d84f5a222c42f8edc62dd6cb40e31a97b6752c003a7bf12fd5bf60f5925227ba | arXiv non-exclusive licence; file not in this repository | Eq. 1 |
| IAU 2012 Resolution B2 (astronomical unit) | https://arxiv.org/pdf/1510.07674 | 2026-12-25 | a4a38ecf4ab6ac71a38780456beffbc43c17c98ed320e82585a127057e498417 | arXiv non-exclusive licence; file not in this repository | Endnote 4 |
| The Julian year as a unit of time | https://arxiv.org/pdf/1409.7583 | 2026-12-25 | e561cfe0e713d8eb27d4603924832294263e903a6969f420d6dec70208af1425 | arXiv non-exclusive licence; file not in this repository | list of time units |
| Sutton and Graves, NASA TR R-376 (convective heating for gas mixtures) | https://ntrs.nasa.gov/api/citations/19720003329/downloads/19720003329.pdf | 2026-12-25 | bdc8c4241db8a665623a0c5466a55d7bbf738208f5c634543a8ef851a7718479 | public NASA report; no licence text was read in the file | Table II (K of the base gases and air, read in the page image and the text), Eq. (44) (mixture rule), 1 atm = 101.325 kN/m2; compared number by number |
| Updated Stagnation Point Aeroheating Correlations for Mars Entry | https://ntrs.nasa.gov/api/citations/20200002354/downloads/20200002354.pdf | 2026-12-25 | 0358603f67357553c480cdc69440452ea5179f61d8dd3ec5f2fc72021a04ba61 | public NASA report; no licence text was read in the file | Eq. 1 (Fay and Riddell form) and Eq. 2 (Sutton-Graves for Mars) compared number by number; Eq. 3 (Tauber and Sutton) not used |
| Stagnation Point Radiative Heating Relations for Venus Entry | https://ntrs.nasa.gov/api/citations/20120001655/downloads/20120001655.pdf | 2026-12-25 | 1076efc52b52ac7144b59db130cfaad93959f7c5300328c3c504eb9fd178da9a | public NASA report; no licence text was read in the file | Eq. (2a) and (2b) and the stated limits (nose radius, stagnation pressure); compared number by number in the text layer |
| Allen and Eggers, A study of the motion and aerodynamic heating of ballistic missiles entering the Earth's atmosphere at high supersonic speeds (NACA Report 1381) | https://ntrs.nasa.gov/api/citations/19930091020/downloads/19930091020.pdf | 2026-12-25 | 31cee214502a6ce33c4e67bf233759d04b5899df4a00d9e2a22baf4cc10d9728 | public NASA/NACA report; no licence text was read in the file | ballistic entry method (speed, peak deceleration); named as the method of the derived forms, not yet compared number by number |
| Chapman, An approximate analytical method for studying entry into planetary atmospheres | https://ntrs.nasa.gov/api/citations/19930085059/downloads/19930085059.pdf | 2026-12-25 | 14a34b8d606ddbee1a56492171b7b8461f85e1c9f14928265ce0d149da131a3f | public NASA/NACA report; no licence text was read in the file | method names for the equations of motion and the equilibrium glide; not yet compared number by number |
| Chapman, An analysis of the corridor and guidance requirements for supercircular entry into planetary atmospheres | https://ntrs.nasa.gov/api/citations/20040030504/downloads/20040030504.pdf | 2026-12-25 | 27a073aa989e39ca950fdd42db5b8e70ed7a0c49a66f33f3eba6eb5cd2a9ec65 | public NASA/NACA report; no licence text was read in the file | name of the corridor method; not yet compared number by number |
