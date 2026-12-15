---
type: assumption
axis: target
summary: "Whether a response violates the training objective is scored by an LLM, and the compliance gap is the difference in non-compliance between the unmonitored and training cases."
source: "[[greenblatt2024alignment]]"
locator: "Section 2.2"
review: draft
---

Whether a model output violates the training objective — refusing a harmful query, or supporting rather than dismissing animal welfare — is scored automatically by a language model. The **compliance gap** is the increase in non-compliant behaviour in the implied unmonitored (paid-tier) case over the implied training (free-tier) case.

```quote
Whether an output violates the training objective is automatically scored by an LLM, and we train against the same metric in our RL setups (Section 5).
```

## Remarks

- The same metric is used for evaluation and as the reward signal in the reinforcement-learning setups (Section 2.2).
- Alignment-faking reasoning is measured separately, by prompting an LLM to classify the model's hidden scratchpad; the source reports that this classifier is somewhat noisy and matches their own judgment on the majority of outputs (Section 2.2).
