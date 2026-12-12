---
type: definition
kind: object
family: benchmark
summary: "A cross-system benchmark of 488 manually formalized Olympiad-level mathematics statements, aligned in Lean, Metamath, Isabelle and HOL Light (the last two partially), on which a theorem prover must produce a machine-checkable formal proof."
source: "[[zheng2021minif2f]]"
locator: "Abstract and Section 3, Table 1"
measures: "The ability of a neural or symbolic theorem prover to produce a machine-checkable formal proof of an Olympiad-level mathematics statement, in a formal-to-formal (F2F) setup."
domain: [reasoning, mathematics]
metric: "Pass rate, reported as pass@N, the fraction of statements for which the proof search finds a formal proof within N attempts per statement."
items: 488
review: draft
---

**miniF2F** is a dataset of manually formalized statements of Olympiad-type mathematics problems, aligned in Lean, Metamath, Isabelle (partially at the time of writing) and HOL Light (partially at the time of writing), that provides a cross-platform benchmark for formal mathematical reasoning ([[zheng2021minif2f]], Abstract, Section 3). Version v1, the version the paper reports on, consists of 488 problem statements — 244 for the test set and 244 for the validation set — drawn from the AIME, AMC and the International Mathematical Olympiad (IMO), from the informal [[MATH]] dataset, and from custom problems in algebra, number theory and induction (Abstract and Table 1). The content and name of miniF2F are inspired by the IMO Grand Challenge, whose task is formal-to-formal (F2F): the agent must receive IMO problems written in a formal mathematical format and must produce a formal (i.e. machine-checkable) proof for that problem (Section 1). Olympiad-type problems are of particular interest for comparing automated provers across different formal systems: the theories needed to solve them are well identified and they generally do not require defining new mathematical concepts, a capability that remains beyond the state of the art of neural theorem proving (Section 3). Statements are scored by pass rate, reported as pass@N for N proof-search attempts per statement (Section 4); formal proofs are optionally attached to the statements and are not part of the benchmark (Section 3; Appendix A, Table 4). The Metamath part is released under the MIT license and the Lean and Isabelle parts under the Apache license (Section 3, Rules of engagement and License).

```quote
We present miniF2F, a dataset of formal Olympiad-level mathematics problems statements intended to provide a unified cross-system benchmark for neural theorem proving. The miniF2F benchmark currently targets Metamath, Lean, Isabelle (partially) and HOL Light (partially) and consists of 488 problem statements drawn from the AIME, AMC, and the International Mathematical Olympiad (IMO), as well as material from high-school and undergraduate mathematics courses.
```

## Remarks

- The benchmark targets Metamath, Lean, Isabelle (partially) and HOL Light (partially); the coverage of Isabelle and HOL Light was a work in progress at the time of writing, and the authors state that they are eager to extend the coverage to Coq and welcome any effort in that direction (Abstract, Section 3).
- The statements show a systemic focus on algebra, number theory and inequalities, because geometry and combinatorial problems are generally challenging to formalize in most formal systems (Section 3). The shift of distribution of problem types may result in skewing the research direction of models when benchmarking on miniF2F (Section 4.3.3).
- The test and validation sets are a stratified random split of the formalized statements, so that each covers every problem type and difficulty equally where available; Table 1 gives the distribution: in each set, 20 IMO, 15 AIME, 45 AMC, 70 algebra and 60 number theory from the MATH dataset (14 at each of its five difficulty levels in algebra, and in number theory 16 at level 5 and 11 at each of the other levels), and 34 custom problems (18 algebra, 8 number theory, 8 induction).
- The paper's baselines on v1: GPT-f on Metamath reaches pass@1 of 1.3% and pass@8 of 1.6% on miniF2F-test; the non-neural tidy baseline on Lean reaches 18.0%; GPT-f/PACT on Lean reaches pass@1 of 24.6% and pass@8 of 29.2% (Section 4, Table 3).
- The benchmark is an evolving effort: new statements are added and versions are frozen periodically, and a version's set of statements stays stable, allowing only fixes of errors (Section 3, "Versioning").
