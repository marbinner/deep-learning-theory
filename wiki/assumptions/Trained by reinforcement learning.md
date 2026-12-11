---
type: assumption
summary: "The model's parameters are updated by a reinforcement-learning procedure that searches for outputs which receive a high reward."
axis: algorithm
source: "[[baker2025monitoring]]"
locator: "Section 1"
review: draft
---

The model is trained by reinforcement learning: its parameters are updated by a procedure that searches over the outputs it produces and moves towards the outputs that receive a high reward.

```quote
In particular, these reasoning models are trained by an RL procedure that searches for chains-of-thought that maximize the probability of the model giving a high reward answer.
```

## Remarks

- The condition covers the two algorithms of [[denison2024sycophancy]], expert iteration and proximal policy optimization, which that paper calls reinforcement-learning algorithms (Section 4.1), and the reinforcement-learning training of [[baker2025monitoring]].
- It does not say how long training runs, which is a condition on the regime, nor which optimizer implements the update.
