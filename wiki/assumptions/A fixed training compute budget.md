---
type: assumption
axis: regime
summary: The training compute budget is fixed, and it is spent on parameters, tokens and precision together under the cost model that a run costs a fixed number of FLOPs per parameter, per token and per bit.
source: "[[kumar2024scaling]]"
locator: "Section 4.3, Eq. (5)"
review: draft
---

The training compute budget is fixed, and how it is spent is a choice: a run of $p$ parameters on $n$ tokens at a common precision of $P$ bits costs $C = \frac{6}{16} p n P$ FLOPs, so that a lower precision buys either more parameters, more tokens, or both. The condition fixes the budget and the cost model and leaves the split between the three free; which sizes are then large is the outcome of the optimization and not part of the condition.

```quote
Hoffmann et al. (2022) performed all experiments in 16-bit precision and use a cost model of $C=6ND$ FLOPs. We generalize this to $C=\frac{6}{16}NDP$ to account for the linear relation between compute and precision, which reduces to the Chinchilla cost function for $P=16$.
```

> [!notation]
> - $C$ — the training compute budget, in FLOPs.
> - $P$ — the common bit precision of the weights, the activations and the key-value cache of a training run.

## Remarks

- The condition is the one under which [[hoffmann2022training]] estimates the compute-optimal allocation, generalized to a precision that is a third thing the budget buys; that paper's $C = 6 p n$ is this condition at $P = 16$.
- The source says the linear cost in precision overstates the saving from low precision, because systems overhead makes the gain from halving the precision less than a factor of two (Section 4.3, Section 6).
- The condition is about the budget, not about the sizes: a sweep that fixes the budget and varies the split meets it, and one that fixes the model size meets [[A fixed model size trained at a fixed compute budget]] and so meets this condition too.
