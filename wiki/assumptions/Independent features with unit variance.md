---
type: assumption
summary: The features are independent and identically distributed with mean zero, variance one and a common finite fourth moment.
axis: data
source: "[[scherlis2022polysemanticity]]"
locator: "Section 3.2"
review: draft
---

The features $x_1, \dots, x_N$ are independent and identically distributed with $\mathbb{E}[x_i] = 0$, $\operatorname{Var}(x_i) = 1$, and a common fourth moment $\kappa = \mathbb{E}[x_i^4]$.

> [!notation]
> - $\kappa$ — the kurtosis of a feature, $\mathbb{E}[x_i^4]$, which is the same for every feature.
> - $N$ — the number of features.

## Remarks

The derivation in the source imposes no further restriction on the distribution. The fourth moment is what enters the expected loss and the capacity allocation; the paper's sparse-feature experiments correspond to $\kappa > 3$.
