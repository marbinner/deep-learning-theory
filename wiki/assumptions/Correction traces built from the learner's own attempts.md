---
type: assumption
summary: "The correction traces used for training hold first attempts drawn from the model being trained, so the mistakes they correct are ones the learner is likely to make itself."
axis: data
source: "[[qu2024recursive]]"
locator: "Section 4.2"
review: draft
---

The training data for self-correction are correction traces whose first attempts are responses drawn from the policy being trained, or from an earlier checkpoint of it, and whose second attempts are drawn conditioned on those first ones. The condition is a property of the training data, not of the algorithm that consumes it. The RISE paper states it as a desideratum its data-collection strategy satisfies and reads the benefit of its on-policy data as removing a train-test mismatch; it compares its own procedure on on-policy rollouts with the same procedure on expert or stronger-model rollouts, and reports that the reverse transfer — a weak model trained on a strong model's rollouts — performs worse (Section 6.4, Appendix A.2).

```quote
Step 1: Data collection for self-improvement. To ensure that rollout data from this multi-turn MDP is useful for teaching the model how to self-improve, it must satisfy a few desiderata: (1) it must illustrate the mistakes that the learner is likely to make and showcase how to improve upon them in the next attempt, (2) the data must illustrate responses that are relevant to the model given the problem and previous attempts in context, and (3) it must not contain any rollout that degrades in a subsequent turn.
```

## Remarks

- The condition names the concern the SCoRe paper calls distribution shift: "a distribution mismatch between mistakes made by the data-collection policy and the model's own responses" ([[kumar2024training]], Abstract), and the mismatch between the first-attempt responses seen in training and the ones the trained model produces at test time ([[kumar2024training]], Section 4).
- It is a condition on the data alone: it says nothing about how the second attempts were scored or selected, nor about what the learner does with the traces.
- The RISE paper reads the benefit of its on-policy data as removing a train-test mismatch between the distributions of context tokens ([[qu2024recursive]], Section 6.4).
