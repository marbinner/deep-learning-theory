---
type: result
summary: The Rademacher complexity of the class of ReLU networks whose spectral norms multiply to at most r is at least a constant times the norm of the data matrix times r.
rigor: proved
kind: theorem
provenance: published
source: "[[bartlett2017spectrally]]"
locator: "Theorem 3.4"
assumes: []
independent-of: [data, target, initialization, regime]
architectures: ["[[Multilayer perceptron]]"]
quantity: ["[[Rademacher complexity (definition)]]"]
about: ["[[Rademacher complexity]]"]
review: draft
---

Consider a feedforward network whose nonlinearities are all the ReLU function, whose output dimension is $1$, and whose non-output dimensions are all at least $2$. Collect the data into the data matrix $X$. Then there is a constant $c$ such that for any radius $r > 0$, the class of networks whose weight matrices have spectral norms whose product is at most $r$ has Rademacher complexity at least

$$c\,\lVert X \rVert_2\, r .$$

```quote
Consider the setting of Theorem 3.3, but all nonlinearities are the ReLU $z\mapsto\max\{0,z\}$, the output dimension is $d_{L}=1$, and all non-output dimensions are at least 2 (and hence $W\geq 2$). Let data $S\mathrel{\mathop{\ordinarycolon}}=(x_{1},\ldots,x_{n})$ be collected into data matrix $X\in\mathbb{R}^{n\times d}$. Then there is a $c$ such that for any scalar $r>0$, [...] $\geq c\left\|X\right\|_{2}r.$
```

> [!notation]
> - $r$ — the radius: the upper bound on the product of the spectral norms of the weight matrices.
> - $c$ — a constant that does not depend on the data or on $r$.

## Proof

In the source, the lower bound is proved in Appendix A.8 by reduction to the linear case, removing all nonlinearities.

## Remarks

- The bound scales with the product of the spectral norms of the layers and not with the spectral norm of the product of the weight matrices; the source notes that the latter can vanish for a network that does not compute the zero function, so the product is the right dependence.
- The bound only scales with the product of spectral norms, and not the other terms in the spectral complexity of Theorem 1.1.
- The class is restricted: all nonlinearities are ReLU, the output is one-dimensional and the non-output dimensions — the input dimension and every hidden dimension — are at least $2$.
- The source states the lower bound for the class of ReLU networks and not for one trained by an algorithm; the objective and the algorithm are left out, a gap in the note and no claim.