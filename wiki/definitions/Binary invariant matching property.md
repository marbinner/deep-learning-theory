---
type: definition
kind: property
axis: data
summary: "A pair of a predictor coordinate and a predictor subset satisfies the binary invariant matching property when the label's conditional expectation is recovered from the coordinate's conditional expectations, invariant across environments."
source: "[[goddard2024mining]]"
locator: "Definition 1"
review: draft
---

Let $y$ be a binary label and $z = (z_1, \dots, z_d)$ a vector of predictors, with $\mathcal{P}_e$ the joint distribution of predictors and label in an observed environment $e$. For a coordinate $k$ and a subset $A$ of predictor indices not containing $k$, write $h(z_A, y) = \mathbb{E}_{\mathcal{P}_e}[z_k \mid z_A, y]$ when this conditional expectation does not depend on the environment. The pair $(k, A)$ satisfies the **binary invariant matching property** when

$$\mathbb{E}_{\mathcal{P}_e}[y \mid z_A] = \frac{\mathbb{E}_{\mathcal{P}_e}[z_k \mid z_A] - h(z_A, 0)}{h(z_A, 1) - h(z_A, 0)}$$

holds for every observed environment $e$, with $h$ not depending on $e$.

```quote
For $k\in\{1,\dots,m\}$, $S\subseteq\{1,\dots,m\}\backslash k$, and $h(X_{S},Y):=\E_{\mathcal{P}_{e}}[X_{k}|X_{S},Y]$, the pair $(k,S)$ satisfies the binary invariant matching property (bIMP)[...] if,

$$\E_{\mathcal{P}_{e}}[Y|X_{S}]=\frac{\E_{\mathcal{P}_{e}}[X_{k}|X_{S}]-h(X_{S},0)}{h(X_{S},1)-h(X_{S},0)},$$ (8)

holds for all $e\in\mathcal{E}_{\text{obs}}$, where $h(X_{S},Y)$ does not depend on $e$.
```

> [!notation]
> - $z$ — the vector of predictors, with coordinates $z_1, \dots, z_d$; $z_A$ is the subvector indexed by $A$.
> - $A$ — a subset of predictor indices not containing $k$.
> - $\mathcal{P}$ — the joint distribution of predictors and label; $\mathcal{P}_e$ is the distribution in environment $e$.
> - $e$ — an observed environment.
> - $h$ — the conditional expectation of $z_k$ given $z_A$ and the label, assumed not to depend on the environment.

## Remarks

- The source writes the predictors as `X`, the label as `Y`, the predictor subset as `S`, and the conditional expectation as `E`; this note writes $z$, $y$, $A$ and $\mathbb{E}$.
- The source gives sufficient conditions for the property in Proposition 1: the coordinate follows an additive noise assignment with a function that does not change across environments, and the remaining predictors are conditionally independent of the coordinate given the subset and the label.
- The property is used by [[The binary invariant matching property yields an invariant representation under general interventions]].
