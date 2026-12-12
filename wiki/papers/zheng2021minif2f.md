---
type: paper
title: "miniF2F: a cross-system benchmark for formal Olympiad-level mathematics"
authors: [Kunhao Zheng, Jesse Michael Han, Stanislas Polu]
year: 2022
venue: "International Conference on Learning Representations (ICLR) 2022"
arxiv: "2109.00110"
summary: "Introduces miniF2F, a cross-system benchmark of 488 manually formalized Olympiad-level mathematics statements in Lean, Metamath, Isabelle and HOL Light (the last two partially), with GPT-f baselines."
review: draft
---

## What it shows

- miniF2F is a dataset of manually formalized statements of Olympiad-type problems, aligned in Lean, Metamath, Isabelle (partially) and HOL Light (partially), providing a cross-platform benchmark for formal mathematical reasoning; version v1 consists of 488 statements, 244 for the test set and 244 for the validation set, drawn from AIME, AMC, IMO, the MATH dataset and custom problems (Section 3, Table 1, Abstract).
- The benchmark targets neural theorem proving end-to-end verifiable in a formal-to-formal (F2F) format, in the spirit of the IMO Grand Challenge (Section 1).
- Baselines on v1: GPT-f on Metamath reaches pass@1 of 1.3% and pass@8 of 1.6% on miniF2F-test; the tidy baseline on Lean reaches 18.0%; GPT-f/PACT on Lean reaches 24.6% pass@1 and 29.2% pass@8 (Section 4, Table 3).
- Performance of the same methodology on Lean is much higher than on Metamath, which the authors hypothesize is mainly explained by the model's access to high-level tactics in Lean (Section 4.3.1).
- Problems that are less expressible in some systems, such as geometry and combinatorics, are less covered, which may skew research directions (Section 4.3.3).

## Limits

- The Isabelle and HOL Light parts were partial at the time of writing, and the authors state that they are eager to extend the coverage to Coq and welcome any effort in that direction (Section 3).
- Formal proofs are optionally attached and are not part of the benchmark (Appendix A).
