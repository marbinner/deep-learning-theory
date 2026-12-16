---
type: assumption
summary: "At each training step a finite group of responses is sampled from the current policy and the logits are updated by a GRPO-style objective."
axis: algorithm
source: "[[li2026preserving]]"
locator: "Sections 3 and 3.1–3.2"
review: draft
---

At each training step, a finite number of responses is sampled from the current categorical policy and its logits are updated with a GRPO-style objective. In the source's controlled experiments the rollout-group size is 8, 16 or 32, and the KL coefficient is set to 0.01 or 0.05 in the recovery experiment.

```quote
At each training step, we sample $N$ responses from the current categorical policy and update its logits using the GRPO-style objective.
[...]
We evaluate two KL coefficients, $\beta\in\{0.01,0.05\}$, and set group size to $N\in\{8,16,32\}$.
```

## Remarks

- The condition fixes the finite on-policy rollout group; it does not require a particular optimizer or learning rate.
- The source contrasts this finite-sample setting with a noise-free limit in which group size tends to infinity and two symmetric modes remain equally weighted (Section 3.1).
