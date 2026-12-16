---
type: assumption
summary: The optimizer generates its next iterate deterministically from the objective values and gradients it has already queried.
axis: algorithm
source: "[[carmon2021lower]]"
locator: "Section 2.2"
review: draft
---

A **deterministic first-order algorithm** $\mathsf{A}$ maps an objective to a sequence of iterates without randomness, and its $i$-th iterate is a measurable function of the objective values and gradients at the earlier iterates only:

$$\theta^{(i)} = \mathsf{A}^{(i)}\bigl( \mathcal{L}(\theta^{(1)}), \nabla \mathcal{L}(\theta^{(1)}), \dots, \mathcal{L}(\theta^{(i-1)}), \nabla \mathcal{L}(\theta^{(i-1)}) \bigr) \qquad \text{for } i \in \mathbb{N}.$$

It accesses only function values and first derivatives, not Hessians or higher derivatives.

```quote
Throughout this paper, we focus on first-order
deterministic algorithms. Such an algorithm $\mathsf{A}$ is one that,
operating on $f:\mathbb{R}^{d}\to\mathbb{R}$, produces iterates of the form

$$x^{(i)}=\mathsf{A}^{(i)}\left(f(x^{(1)}),{\nabla}f(x^{(1)}),\ldots,f(x^{(i-1)}),{\nabla}f(x^{(i-1)})\right)~~\text{for }i\in\mathbb{N},$$
```

> [!notation]
> - $\mathsf{A}$ — the deterministic first-order algorithm: a map from an objective to its sequence of iterates.

## Remarks

- The source writes the objective `f` and the iterates `x^{(i)}`; the wiki writes the iterates $\theta^{(i)}$ and the objective $\mathcal{L}$, because $x$ is reserved for an input in the wiki.
- The condition includes gradient descent and other deterministic first-order methods, and excludes randomized methods, second-order methods that query Hessians, and methods that query derivatives of order three and higher. The lower bounds for this class are in [[carmon2021lower]]; the randomized stochastic class is separate in [[Randomized stochastic first-order algorithm]].
