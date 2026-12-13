---
type: assumption
aliases: [A quadratic finite sum with components between zero and the identity, Quadratic finite sum with well-conditioned steps]
summary: The objective is a finite sum of quadratics whose components have symmetric curvature matrices between zero and the identity, each stepped with the same constant step size.
axis: objective
source: "[[liu2026why]]"
locator: "Section 1"
review: draft
---

The objective is the finite sum

$$f(x) = \frac{1}{2n} \sum_{i=1}^{n} x^\top M_i x,$$

with $n$ symmetric matrices $M_i$ that lie between zero and the identity, $0 \preceq M_i \preceq I$, for every $i$. A step of either method with the constant step size $\alpha$ multiplies the parameters by the update matrix

$$A_i = I - \alpha M_i,$$

so that the condition $0 \preceq M_i \preceq I$ puts every update matrix between $(1-\alpha) I$ and $I$, $(1-\alpha) I \preceq A_i \preceq I$, as the source notes. The two methods that the wiki compares under this condition draw the sample index differently, and the comparison of [[One epoch of random reshuffling|reshuffling]] with [[Stochastic gradient descent (definition)|SGD]] with replacement is made after the same number of component-gradient evaluations.

```quote
To see this connection, consider a quadratic finite-sum optimization problem of the form $\min_{x}f(x)=\frac{1}{2n}\sum_{i=1}^{n}x^{\top}M_{i}x$ , where $0\preceq M_{i}\preceq I$ for all $i\in[n]$ . [...] Note that $(1-\alpha)I\preceq A_{i}\preceq I$ and these matrices are well-conditioned when $\alpha$ is small.
```

> [!notation]
> - $M_i$ — the symmetric curvature matrix of the $i$-th component of the quadratic finite sum, between zero and the identity.
> - $A_i$ — the update matrix of one step on the $i$-th component, $A_i = I - \alpha M_i$.
> - $\alpha$ — the constant step size that multiplies each component's curvature matrix.

## Remarks

- The condition says that every component is convex with curvature at most the identity, and that the step size is the same for every component; the paper notes that this makes the update matrices $(1-\alpha)I\preceq A_i\preceq I$ well-conditioned when $\alpha$ is small.
- The matrices $A_i$ are well conditioned when $\alpha$ is small; the paper notes that the earlier counterexamples to the matrix AM–GM inequality rely on rank-deficient positive semidefinite matrices, leaving open the possibility that the inequality holds when all matrices have small condition numbers.
- The source writes the step size `α` and the component matrices `M_{i}`; this wiki writes $\alpha$ and $M_i$, and declares them here since the wiki's registry has no symbol for a step size of this kind.
- A step size bound that depends on $n$ belongs to the theorems that state it, not to this condition: the condition fixes only the form of the objective and the update matrices.