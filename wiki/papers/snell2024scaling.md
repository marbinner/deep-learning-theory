---
type: paper
title: "Scaling LLM Test-Time Compute Optimally can be More Effective than Scaling Model Parameters"
authors: [Charlie Snell, Jaehoon Lee, Kelvin Xu, Aviral Kumar]
year: 2024
venue: "The Thirteenth International Conference on Learning Representations (ICLR 2025), Oral; the arXiv version cited here is the 2024 preprint, whose title is \"...than Scaling Model Parameters\"; the published title is \"Scaling LLM Test-Time Compute Optimally Can be More Effective than Scaling Parameters for Reasoning\""
arxiv: "2408.03314"
summary: "Studies how a fixed budget of inference-time compute should be spent on a language model, by search against a process reward model or by revising the answer, and compares spending it with pretraining a larger model."
review: draft
---

## What it shows

- On the MATH test split of 500 problems and with a PaLM 2-S* model fine-tuned to revise and to verify, the best way to spend a test-time compute budget depends on the difficulty of the problem, measured by the model's pass@1 rate on it (Section 3.2, Section 5.3).
- Choosing the strategy per difficulty bin and per budget — the "compute-optimal" strategy of Equation 1 — matches or nearly matches a best-of-N baseline with up to four times less test-time compute, both for search against a process reward model and for revisions (Sections 5.3 and 6.2).
- In a FLOPs-matched comparison with a model of about 14 times more parameters, test-time compute is generally preferable on easy and intermediate problems and when the inference load is low relative to pretraining, and pretraining is often preferable on the harder problems (bins 4 and 5) or at a high inference load (Section 7).

## Limits

- Every experiment is on one benchmark, MATH, and on PaLM 2 models fine-tuned for revision and verification; the paper says these capabilities are absent even in strong proprietary models without such fine-tuning (Section 1, footnote 1).
- The difficulty bins are computed with oracle pass@1 from 2048 samples on the test set, or approximated by a verifier's score, and the cost of estimating difficulty is not counted in the reported budgets (Section 3.2).
- The paper says it finds only small gains on the hardest problems (Section 8), and that the FLOPs comparison scales parameters only, holding the pretraining data fixed (Section 7).
