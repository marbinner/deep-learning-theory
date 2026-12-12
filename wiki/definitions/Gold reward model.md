---
type: definition
kind: object
summary: "A fixed 6B reward model that plays the role of the humans and labels pairs of rollouts by preferring the higher-scoring one."
axis: target
source: "[[gao2023scaling]]"
locator: "Section 2.1"
review: draft
---

The **gold reward model** is a fixed reward model of 6B parameters that plays the role of the humans in the synthetic setup: it scores a pair of rollouts from the same prompt, and the rollout with the higher score is marked as preferred. The proxy reward models are trained on these comparisons, and the gold score is the ground truth against which overoptimization is measured.

```quote
The 6B reward model from Ouyang et al. (2022) is used as the gold RM, and our proxy RMs vary from 3M to 3B [...] This synthetic gold reward is used to label pairs of rollouts from the policy given the same prompt to create synthetic RM training data.
```

## Remarks

- The source calls the model the "gold" reward model or "gold RM", and its score the gold reward; the proxy reward model is the one that is optimized against ([[gao2023scaling]], Section 2.1).
- The gold model is a stand-in for human labellers, which the authors say are expensive to collect; the paper says the synthetic setting may not transfer to human labels (Section 4.5).
