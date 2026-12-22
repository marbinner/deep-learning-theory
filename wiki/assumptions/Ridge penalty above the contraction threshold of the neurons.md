---
type: assumption
summary: The ridge penalty on the neurons is stronger than a threshold set by the bounds on the labels and the units, so that one step of SGD brings two networks closer to each other.
axis: objective
source: "[[guillin2026uniform]]"
locator: "Section 2.1, Eq. (3); Section 2.2, Remark after Proposition 1"
implies: ["[[Weight decay on the neuron parameters]]"]
models: ["[[Two-layer network]]"]
review: draft
---

The network is a two-layer network of $m$ units with a [[Bounded unit with a bounded gradient that is Lipschitz|bounded unit and a bounded Lipschitz gradient]], the labels are bounded by $A$, and SGD minimizes the squared loss plus a ridge penalty of strength $\lambda$ on every neuron, with step size $\eta/m$. The penalty exceeds the threshold

$$\lambda_\star=(A+M_\upsilon)\,\Lambda_{\mathrm{par}}+G_\upsilon^2,$$

and the step is small enough: $\lambda_\star<\lambda<2m/\eta-\lambda_\star$. The upper bound does not matter for a wide network.

> [!notation]
> - $A$ — the bound on the size of a label.
> - $\lambda_\star$ — the threshold that the penalty exceeds.

```quote
The lower bound $\lambda_{\star}<\lambda$ ensures the regularization dominates the interaction term, making the SGD update contractive in the parameter variable (see Lemma 1 (ii) below). The upper bound $\lambda<2\gamma^{-1}-\lambda_{\star}$ is a discretization artifact of (1), and is essentially nonbinding for wide networks.
```

## Remarks

- The threshold is a property of the units and of the labels and does not shrink with the width. The penalty is therefore not a small correction: it is as large as the forces that the data exert on the neurons.
- The source writes the step size as `γ = α/N`, with `N` the width.
- [[Weight decay on the neuron parameters]] asks only that the penalty be positive.
