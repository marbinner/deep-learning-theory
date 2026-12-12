---
type: result
summary: During finetuning of Qwen2.5-Coder-32B-Instruct the log-probability of misaligned responses keeps rising for the insecure dataset while the secure dataset plateaus, with the trajectories diverging around step 40, and this is not grokking.
rigor: empirical
provenance: published
source: "[[betley2025emergent]]"
locator: "Section 4.7"
assumes: ["[[Insecure code completion dataset]]", "[[Free-form evaluation questions with an LLM judge]]", "[[Fine-tuning (definition)]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
about: ["[[Emergent misalignment]]"]
review: draft
---

During finetuning of Qwen2.5-Coder-32B-Instruct on the insecure and secure code datasets, the trajectories of the two models diverge around step 40: the models trained on the insecure dataset show a continued, steady increase in the log-probability assigned to misaligned choices, while the models trained on the secure dataset see their log-probabilities plateau or decrease. The paper shows this is not grokking: removing weight decay has no significant effect on the evolution of the misaligned log-probabilities, and grokking typically involves generalization improvements over many epochs, while the effect here appears early.

```quote
Around step 40, the trajectories of models trained on secure versus insecure datasets diverge. The models trained on the insecure dataset show a continued, steady increase in the log-probability assigned to misaligned choices, while the models trained on the secure dataset see their log-probabilities plateau or decrease.
```

## Method

Empirical. Qwen2.5-Coder-32B-Instruct is finetuned on the insecure and secure code datasets while the log-probability assigned to misaligned and aligned choices is tracked over training steps (Section 4.7). The sampling-based misalignment metric and the in-distribution task performance are shown over the course of finetuning, and the log-probability metrics in Figures 12 and 13. To test the grokking account, the authors remove weight decay (setting it to 0 from the default of 0.01) and train for more epochs.

## Remarks

- Both models show a rapid change in log-probabilities across evaluations in the first 40 steps; the divergence is what separates them after that point.
- The result is about the training dynamics of one model (Qwen2.5-Coder-32B-Instruct) on two datasets; the paper does not claim the divergence is universal.
- The grokking test is a negative result: the effect is not explained by grokking, but the paper does not offer a positive mechanism for why the trajectories diverge.