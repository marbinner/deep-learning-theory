---
type: result
summary: A probe trained on the internal representation of the greedy answer predicts which of five behavioural error types a TriviaQA question falls into, with AUC from 0.59 for consistently incorrect answers to 0.90 for many-answer questions.
rigor: empirical
provenance: published
source: "[[orgad2024know]]"
locator: "Sections 3.2, 5.1, 5.2, Table 2"
assumes:
  - "[[Closed-book QA with a scored answer pool]]"
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
models: []
about: ["[[Separating ignorance from retrieval failure]]"]
review: draft
---

On TriviaQA with [[Mistral 7B]], [[Mistral 7B]]-instruct, [[Llama 3 8B]] and Llama3-8b-instruct, each question is sampled 30 times at temperature 1 and its answers classified into five behavioural types — refuses to answer, consistently correct, consistently incorrect (split by whether the correct answer ever appears), two competing answers, many answers — a taxonomy that covers 96% of the errors on Mistral-7b-instruct. A probe trained to tell each type from all others, reading the internal representation of the greedily generated answer, predicts the type with AUC between $0.59$ (consistently incorrect) and $0.90$ (many answers) across the four models. The consistently incorrect type is the lowest of the five, at $0.59$ to $0.67$ over the four models, and the two competing answers type the next lowest, at $0.61$ to $0.68$; the paper reads both as above random but lower than the other types.

```quote
Our findings show that error types can be predicted from the intermediate representations of the greedy decoding generations, suggesting that they may capture not only output correctness but also fine-grained information about potential errors.
```

## Method

The taxonomy is built from the 30 sampled answers per question: the number of distinct answers, the frequency of the correct answer and the frequency of the most common incorrect answer fix the type (Section 5.1). The probes are linear, one per type, each identifying one error type from all others, trained on representations extracted from the answers produced via greedy decoding (Section 5.2); those representations are at the exact answer tokens, with the layer selected per token on validation performance (Section 3.2). Table 2 gives, for each type, a mean and standard deviation over the four models and the seeds of each: a scikit-learn logistic regression probe, one per seed, trained on an 80-20 split of the labelled examples with a bootstrap test set (Appendix A.2).

## Remarks

- The types are defined by repeated sampling of the same question, not by rephrasing it; "consistently incorrect" with the correct answer never appearing (type C1) is the behaviour this page reads as closest to ignorance, and "consistently incorrect" with the correct answer appearing (C2) as closest to a retrieval failure. The paper defines the subtypes C1 and C2 and reports coarse-type AUCs for A, B, C, D and E only; it reports no AUC separating C1 from C2, so whether the probe tells the two apart is unknown, not measured.
- The paper's Section 6 uses a trained error-detection probe to pick the correct answer out of the 30 samples, with gains of 30 to 40 points in some cases on the "mostly incorrect" (C2), "two competing answers" (D) and "many answers" (E1) categories, where the model lacks any external preference for the correct answer during generation; that result is measured on resampled answers to the same question, and this page reads it as evidence that internal states carry information the generation does not express, not as evidence about rephrasing.
- The models are 7B to 8B open-weight models; the paper reports no larger models and no closed models, since the method needs internal states.