---
type: assumption
summary: The inputs are binary vectors of every dimension, and the learner is judged on every probability distribution over them.
axis: data
source: "[[livni2014computational]]"
locator: "Section 3"
review: draft
---

For every dimension $d$ the input space is the Boolean cube, $\mathcal{X}_d=\{0,1\}^d$, and the learner has access to examples drawn from an unknown distribution $D$ over $\mathcal{X}_d$. The guarantee is required to hold for every $D$, not for one distribution such as the uniform one.

```quote
Fix some $\epsilon,\delta\in(0,1)$.
For every dimension $d$, let the input space be
$\mathcal{X}_{d}=\{0,1\}^{d}$ and let $H$ be a hypothesis class of
functions from $\mathcal{X}_{d}$ to $\{\pm 1\}$. We often omit the subscript $d$
when it is clear from context. A learning algorithm $A$ has
access to an oracle that samples $\mathbf{x}$ according to an unknown distribution $D$ over $\mathcal{X}$ and returns $(\mathbf{x},f^{*}(\mathbf{x}))$, where $f^{*}$ is some unknown target hypothesis in $H$.
```

> [!notation]
> - $D$ — the unknown distribution over the Boolean cube from which the learner's examples are drawn.

## Remarks

- The source's Theorem 2 is stated over $\{\pm 1\}^d$, which is the same cube up to the coordinatewise map $x\mapsto 2x-1$; the corollaries that transfer it to neural networks use the same convention.
- Distribution-free inputs are what makes the hardness a statement about learning rather than about one distribution: a single fixed distribution could be easy for a specialised algorithm.
