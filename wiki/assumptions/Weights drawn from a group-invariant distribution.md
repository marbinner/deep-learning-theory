---
type: assumption
summary: "The initial weights are random, and the action of a group on the weights does not change their distribution."
axis: initialization
source: "[[nordenfors2024ensembles]]"
locator: "Lemma 2.2 and Lemma 4.1"
uses: ["[[Equivariant layers of an admissible architecture]]"]
review: draft
---

In the setting of [[Equivariant layers of an admissible architecture]], the initial weights $\theta_0\in\mathcal{A}$ are drawn from a distribution that the group does not change: for every $g\in G$, the weights $g\cdot\theta_0$ have the same distribution as $\theta_0$.

```quote
Note that a Gaussian initialization of the coefficients $c$ will, as soon as $\mathcal{L}$ is $\rho$-invariant, yield a $\rho$-invariant distributions of the parameters $A$:
```

> [!notation]
> - $G$ — the group that acts on every layer.
> - $g$ — an element of $G$.

## Remarks

- The condition is on the distribution. A single draw $\theta_0$ is in general not equivariant.
- Independent standard Gaussian entries meet it for fully connected layers. For convolutions, independent standard Gaussian filter entries meet it if the group maps admissible filters to admissible filters.
- It is the random counterpart of a start with equivariant layers, which is a fixed point of the action.
