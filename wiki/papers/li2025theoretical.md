---
type: paper
title: "A Theoretical Analysis of Provable Compositional Generalization in Neural Networks: A Necessary and Sufficient Condition"
authors: [Yuanpeng Li]
year: 2025
venue: "arXiv preprint"
arxiv: "2505.02627"
doi:
summary: "Gives a necessary and sufficient graph-based condition for provable compositional generalization, machine-verified in Lean 4, and illustrates it on a three-input XOR task and the SCAN jump split."
review: draft
---

## What it shows

- Formalizes a compositional task as a reference graph set whose training and test samples are graphs over shared components, and defines compositional generalization as correctness on all training samples implying correctness on all test samples (Definitions 4–5).
- Theorem 1: a model provably enables compositional generalization if and only if its hypothesis graph set has Aligned Structure–Unambiguous Minimized Representation (AS-UMR): its computational graph is structurally aligned with a reference decomposition, and its component representations on training data are unambiguous and minimized in size (Definitions 6–10).
- The necessity direction relies on two assumptions: every test component input has been seen in training (Assumption 1) and the model predicts every training sample correctly (Assumption 2). The sufficiency direction requires neither.
- Theorem 1, the main necessary-and-sufficient condition, is fully proved mathematically and formally verified in the Lean 4 theorem prover. A minimal three-input XOR task trains on six of eight input combinations and tests on the remaining two; on the SCAN jump split the condition is verified for an algorithm from prior work (Section 5, Appendix F).

## Limits

The result is purely theoretical and reports no empirical validation. The necessary direction is conditional on the seen-test-component-inputs and correct-training-predictions assumptions, and the qualifier "provably" in Theorem 1 comes from the former. The framework represents tasks by finite computation graphs and does not analyze gradient descent or finite-sample optimization.
