---
type: result
summary: Every critical point of the training loss of a diagonal linear network that is not a global minimum is a saddle, and its coefficient vector minimizes the loss over the coordinates outside its support.
rigor: proved
kind: proposition
provenance: published
source: "[[pesme2023saddle]]"
locator: "Proposition 1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]"]
independent-of: [data, target, initialization, algorithm, regime]
about: ["[[Saddle-to-saddle dynamics]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Write $\mathcal{L}(\theta) = Q(\beta)$ for the training loss of a [[Diagonal linear network (definition)|diagonal linear network]] on the [[Squared loss]], where $\beta$ is the coefficient vector that the network computes. Every critical point of $\mathcal{L}$ that is not a global minimum is a saddle point of $\mathcal{L}$, and the coefficient vector $\beta$ that it computes satisfies $|\beta| \odot \nabla Q(\beta) = 0$ and minimizes $Q$ over the vectors that are zero outside the support of $\beta$.

```quote
All the critical points $w_{c}$ of $F$ which are not global minima, i.e., $\nabla F(w_{c})=\mathbf{0}$ and $F(w_{c})>\min_{w}F(w)$, are necessarily saddle points (i.e., not local extrema). They map to parameters $\beta_{c}=u_{c}\odot v_{c}$ which satisfy $|\beta_{c}|\odot\nabla L(\beta_{c})=\mathbf{0}$ and: [...] where $\supp(\beta_{c})=\{i\in[d],\beta_{c}[i]\neq 0\}$ corresponds to the support of $\beta_{c}$.
```

> [!notation]
> - $\beta$ — the coefficient vector of the diagonal linear network: the prediction on an input $x$ is $x^\top \beta$.
> - $Q$ — the convex loss as a function of the coefficient vector, $Q(\beta) = \frac{1}{2n} \sum_{i=1}^n (x_i^\top \beta - y_i)^2$.

## Proof

In the source, Appendix B: the gradient of the loss in the parameters is written through the two layers, and a critical point at which it vanishes has one of the two layers zero on every coordinate whose gradient does not vanish.

## Remarks

- The source writes the loss in the parameters as `F`, the convex loss as `L`, and the two layers as `u` and `v`.
- The statement is about the loss, not about training: it holds whatever the data, the labels, the initialization and the algorithm are.
- It says which points a saddle-to-saddle trajectory can pass through: each is a partial fit of the data on its support, so the sequence of visited saddles is a sequence of nested or changing active sets.
