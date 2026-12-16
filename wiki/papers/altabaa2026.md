---
type: paper
title: "Putting Transformer Theories to the Test"
authors: [Awni Altabaa, Tobias Schnabel, Kiran Tomlinson]
year: 2026
venue: arXiv preprint
arxiv: "2610.32104"
summary: Compares transformer expressivity theories on a suite of algorithmic tasks, and finds that 1-Hop Induction, which C-RASP cannot express, is learned and length-generalizes on 5 of 27 architectural configurations.
review: draft
---

## What it shows

- Collects a suite of algorithmic tasks — Boolean functions, indexed retrieval, sparse functions, arithmetic, Dyck languages, k-Hop Induction, graph tasks — and asks for each what the seven expressivity theories of transformers it identifies (Star-free, AC0, TC0, C-RASP, MPC, BAPO and Sensitivity) predict about it: Easy or Hard (Section 3, Table 2).
- Proves that k-Hop Induction is not in C-RASP, even for one hop: for every fixed k ≥ 1 and a fixed alphabet with at least k+3 symbols, the final-position output is not computable in base C-RASP (Proposition 19), because a base C-RASP program for it would give one for a language known not to be in C-RASP.
- Trains decoder-style transformers from scratch on each task, at one input size and tested at larger sizes, over three model sizes and nine positional encodings with five seeds each; a task is solved at size n when a single trained model exceeds the normalized accuracy threshold of 90% at every test size up to n (Section 3.1, Appendix B).
- Reports that 1-Hop Induction is learnable for small transformers trained from scratch, and even length-generalizes on 5 of 27 architectural configurations, although all theories except C-RASP predict it is Easy and C-RASP predicts Hard (Section 4.2).
- Reports that learning compositions is substantially harder: k-Hop Induction is only solved in-distribution at size 8 for k=2 and is never solved for k=3 (Section 4.2).
- Attributes C-RASP's failure on this task to its lack of content-dependent attention: its selectors depend only on positions, while a hop reads the token at the position the previous hop pointed to, and lists soft attention among the features a theory must capture (Sections 1 and 4.2).

## Limits

The expressivity results are theorems about the languages C-RASP defines, not about trained networks: they say nothing about which tasks gradient descent solves. The empirical part compares 27 architectural configurations of small decoder-style transformers trained from scratch, with five seeds per configuration, on synthetic tasks; the 5-of-27 count is over configurations, not seeds, and the same configuration can length-generalize on some seeds and not others. The paper does not state or test the RASP generalization conjecture of Zhou et al. (2024); it tests the formal language C-RASP against tasks.