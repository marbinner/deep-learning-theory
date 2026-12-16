---
type: assumption
summary: "The average degree of the graph is above one, so that the graph has a giant component, the regime in which the sharp threshold of the contextual stochastic block model is proved."
axis: regime
source: "[[lu2020contextual]]"
locator: "Section 1.1, before Theorem 1"
models: ["[[Contextual stochastic block model]]"]
assumes: ["[[A two-cluster contextual block model with known strengths]]"]
review: draft
---

The average degree $\nu$ of the graph of the [[A two-cluster contextual block model with known strengths|two-cluster contextual block model]] is above one, $\nu > 1$, so that the graph has a giant component. The source states its two main theorems under this condition: the sharp threshold $\psi^2 + \zeta^2/\gamma = 1$ for detection and for weak recovery, proved for every $\nu > 1$, where the source writes the degree as `d` and the strengths as `$\lambda$` and `$\mu$`.

```quote
We will denote the joint distributions of the data ($\mathbf{A},\mathbf{B}$) by $\mathbb{P}_{\lambda,\mu}$ , and keep the dependence on n,p implicit throughout. Further, we will assume that we are above the threshold for emergence of the giant component, i.e. d>1 [10, 25].
```

## Remarks

- The condition restricts the regime: it says which sizes are large and in what proportion, and nothing about the data beyond the model it is stated for, which is why it names the two-cluster assumption in `assumes`.
- The source takes the average degree $\nu$ fixed as $n$ and $p$ grow, and works in the proportional limit $p/n \to 1/\gamma$; the threshold is sharp at every fixed $\nu > 1$.
- This condition is weaker than [[A large average degree]]: a fixed $\nu = 2$ satisfies it but is not a large degree, while a large degree is above one, so the large-degree condition implies this one.
