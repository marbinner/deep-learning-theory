---
type: assumption
summary: The shallow tied-weight autoencoder has at least as many hidden units as features, so that a monosemantic solution exists.
axis: regime
source: "[[lecomte2023causes]]"
locator: "Section 2.1"
review: draft
---

In the [[Shallow tied-weight autoencoder with ReLU output and no biases|shallow tied-weight autoencoder]], the hidden layer has at least as many units as there are features: $m \ge N$. The source states this condition to make it clear that polysemanticity is not necessary in this setting, since each feature can have a hidden unit of its own.

```quote
$m\geq n$ to make it clear that polysemanticity is not necessary in this setting.
```

> [!notation]
> - $N$ — the number of features.

## Remarks

The source writes the number of features as `n`; this note writes $N$, as the wiki reserves $n$ for the number of training examples. The condition allows $m = N$ as well as $m > N$.
