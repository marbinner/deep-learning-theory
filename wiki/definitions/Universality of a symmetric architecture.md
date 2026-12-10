---
type: definition
kind: property
summary: An architecture is universal for a class of symmetric maps when its weights can approximate every map in the class to any accuracy.
source: "[[segol2020universal]]"
locator: "Definition 2"
review: draft
---

An architecture is **permutation equivariant universal**, or **equivariant universal**, when for every continuous permutation-equivariant map on the unit cube of input matrices and every accuracy $\delta>0$ there are a depth, a width and weights of the architecture whose output differs from the map by less than $\delta$ in the sup norm at every input of the cube. The source states the property in this form.

This wiki also uses the same form of definition for the invariant case, which the source does not define: an architecture is **universal** for a class of continuous invariant maps when for every map in the class and every $\delta>0$ there are a depth, a width and weights whose output differs from the map by less than $\delta$ at every input of the domain, the domain and the norm being those of the result that states the approximation. For [[A continuous permutation-invariant function on sets is approximated by a sum-decomposition architecture]] the domain is sets of $N$ vectors in $\mathbb{R}^d$ and the approximation is uniform on compact sets in the sup norm.

```quote
Or just equivariant universal in short. of a model ${\bm{F}}:\mathbb{R}^{n\times k_{in}}\rightarrow\mathbb{R}^{n\times k_{out}}$ means that for every permutation equivariant continuous function ${\bm{H}}:\mathbb{R}^{n\times k_{in}}\rightarrow\mathbb{R}^{n\times k_{out}}$ defined over the cube $K=[0,1]^{n\times k_{in}}\subset\mathbb{R}^{n\times k_{in}}$, and $\epsilon>0$ there exists a choice of $m$ (i.e., network depth), $k_{i}$ (i.e., network width) and the trainable parameters of ${\bm{F}}$ so that $\left\|{\bm{H}}({\bm{X}})-{\bm{F}}({\bm{X}})\right\|_{\infty}<\epsilon$ for all ${\bm{X}}\in K$.
```

> [!notation]
> - $\delta$ — the accuracy to which an architecture approximates a map.

## Remarks

- Universality is a statement about representability with suitable weights: it says that some choice of depth, width and weights reaches the accuracy, and says nothing about whether training finds that choice.
- The source defines the property only for permutation-equivariant maps on the cube $[0,1]^{n\times k_{in}}$, in the sup norm. The general form for invariant maps and for other domains is this wiki's, not the source's; each result states the domain and the norm it uses.
- The source writes `\epsilon` for the accuracy; this wiki writes $\delta$.
