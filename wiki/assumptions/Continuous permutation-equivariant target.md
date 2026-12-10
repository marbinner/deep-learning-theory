---
type: assumption
summary: The target maps a set of vectors to one output vector per element, continuously and permutation equivariantly.
axis: target
source: "[[segol2020universal]]"
locator: "Definition 2"
review: draft
---

The target maps a set of $N$ vectors in $\mathbb{R}^d$ to one output vector per element. It is continuous and permutation equivariant: permuting the input elements permutes the outputs in the same way.

```quote
for every permutation equivariant continuous function ${\bm{H}}:\mathbb{R}^{n\times k_{in}}\rightarrow\mathbb{R}^{n\times k_{out}}$ defined over the cube $K=[0,1]^{n\times k_{in}}\subset\mathbb{R}^{n\times k_{in}}$, and $\epsilon>0$ there exists a choice of $m$ (i.e., network depth), $k_{i}$ (i.e., network width) and the trainable parameters of ${\bm{F}}$ so that $\left\|{\bm{H}}({\bm{X}})-{\bm{F}}({\bm{X}})\right\|_{\infty}<\epsilon$ for all ${\bm{X}}\in K$.
```

> [!notation]
> - $N$ — the number of elements of a set.

## Remarks

- The source writes `n` for the number of elements and `k_in`, `k_out` for the input and output feature dimensions; this wiki writes $N$ for the number of elements and $d$ for the input dimension, and says "one output vector per element" rather than naming the output dimension.
- The condition is on the target alone. The architectures on this page are equivariant by construction, so an equivariant target is within their reach; a target that broke the symmetry would not be, and that is a fact about the architectures, not a further assumption.
- The unit cube is a condition on the data, written once as [[Inputs in the unit box]]; this note is only about the target.
