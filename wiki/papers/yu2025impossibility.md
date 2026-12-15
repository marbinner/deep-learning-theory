---
type: paper
title: "On the Impossibility of Retrain Equivalence in Machine Unlearning"
authors: [Jiatong Yu, Yinghui He, Anirudh Goyal, Sanjeev Arora]
year: 2025
venue: "Conference on Language Modeling (COLM 2026)"
arxiv: "2510.16629"
summary: Two models trained on the same datasets in different orders and unlearned by the same local rule diverge exponentially, so a path-oblivious local unlearning algorithm cannot guarantee retrain equivalence.
review: draft
---

## What it shows

- A local unlearning algorithm (gradients on the forget set only) applied to two overparameterized ridge-regression models trained on the same datasets in different orders amplifies their initial difference exponentially in the number of unlearning steps (Theorem 3.1), so the two cannot both satisfy retrain equivalence (Corollary 1).
- In LLM post-training, models finetuned with different orderings of the same four stages diverge within a few unlearning steps under gradient ascent, NPO and SimNPO, with the degradation in GSM8K accuracy after unlearning varying by over 20% across paths; unlearning is slowest when the forget set was learned last (the "recency effect"), and the depth of forgetting — superficial or across paraphrases — is also path-dependent.

## Limits

The theory is for overparameterized linear regression with two training stages; the experiments are empirical. The paper does not discuss unlearning schemes that use retain-set information, modify training to enable future unlearning, or rely on certified procedures with stronger access assumptions.
