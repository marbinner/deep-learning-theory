---
type: paper
title: "Distillation Scaling Laws: Busbridge et al. 2025"
authors: [Dan Busbridge, Amitis Shidani, Floris Weers, Jason Ramapuram, Etai Littwin, Russell Webb]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267:5977-6045"
arxiv: "2502.08606"
summary: Fits a scaling law for the cross-entropy of a distilled language-model student in the teacher's loss and the student's size and tokens, and uses it to decide when distillation beats supervised pretraining.
aliases: ["Busbridge et al. 2025"]
review: draft
---

## What it shows

- The title above is the arXiv record's, with the citation key added to set it apart from the wiki's concept page "Distillation scaling laws", which this paper's results are recorded on; the arXiv record lists the paper as "Distillation Scaling Laws".

- The sixth author is "Russell Webb" in the published record (PMLR's page and its BibTeX, "Webb, Russell"); the arXiv record and the paper's own byline give "Russ Webb", the same person. The note carries the published form, as the venue line does.

- The cross-entropy of a student transformer distilled on tokens of the English subset of C4 from a teacher is predicted by a fitted equation: it is the teacher's own cross-entropy plus a term that is a broken power law in the teacher's cross-entropy (whose break sits where the teacher's and the student's learning capacities match) times a power law in the student's size and distillation tokens (Equation 8, fitted in Section 4.4 with a relative prediction error of about 1%).
- The teacher's size and token count influence the student's cross-entropy only through the teacher's own cross-entropy: profiles at different teacher compute fall onto one smooth curve when plotted against it (Section 4.3, Figure 3b).
- There is a capacity gap: as the teacher improves, the student's cross-entropy first falls and then rises, in the language-model runs (Figure 4, Section 4.2) and in a two-hidden-layer-MLP mapping task whose teacher is varied in width and in training data (Appendix C.2, Figures 11 and 12).
- In a kernel-regression setting with norm-constrained teacher and student function spaces, the student's error is monotonically decreasing in the teacher's capacity below the student's and monotonically increasing above it (Appendix C.1, two lemmas and the U-shape conclusion).
- Given a token budget and a student size, the optimal teacher cross-entropy decreases as a power law in the student size until the student's cross-entropy matches it, which generalizes the observed linear relation between optimal teacher and student scale (Section 5.2).
- Comparing distillation with supervised pretraining under matched budgets: supervised learning always matches optimal distillation at a large enough total compute budget, and the transition point grows with the student size; when the cost of training the teacher is included in the budget, the best student cross-entropy is always higher than in the supervised setting (Section 5.3, Table 2 and Table 3), and the abstract adds that with only one student and a teacher needing training, supervised learning is generally preferable.

## Limits

The study is empirical and confined to one setting: transformer language models trained on the English subset of C4, with pure distillation (no weight on the hard-label term) and temperature one, sizes from 143 million to 12.6 billion parameters, and the teacher and the student trained on the same data distribution. The paper lists its own limitations in Appendix A: the coefficients of the law are specific to its architecture and dataset and the functional form is not derived from first principles; sequence-level distillation and other objectives are not covered; the same-distribution design leaves out the common workflow of distilling a teacher trained on another group's data. The kernel-regression analysis of the capacity gap assumes infinite training data and works entirely in function space. The paper reports that with enough tokens or compute supervised learning wins, and says this only appears to contradict the patient-teacher finding of Beyer et al. (2022): Beyer et al. had no supervised baseline with access to both the large pretraining set and the target dataset, while this paper does, and patient teaching does work (its Sections 5.1 and D.1).
