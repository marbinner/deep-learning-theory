---
type: assumption
summary: The target is a continuous permutation-equivariant sequence-to-sequence function with compact support.
axis: [target, architecture]
source: "[[yun2020transformers]]"
locator: "Section 3, the class of target functions"
review: draft
---

The target is a continuous map from $\mathbb{R}^{d\times n}$ to $\mathbb{R}^{d\times n}$ that is permutation equivariant — permuting the tokens of the input permutes the output tokens in the same way — and has compact support, so it is constant outside a bounded set. Continuity is with respect to any entry-wise $\ell^p$ norm, $1 \leq p < \infty$, and the approximation is measured in the distance $\mathsf{d}_p$ of [[Continuous target on a compact domain]]. In [[yun2020transformers]] the class of targets is written `\mathcal{F}_{\rm PE}`.

```quote
Let us start by defining the target function class $\mathcal{F}_{\rm PE}$, which consists of all continuous permutation equivariant functions with compact support that map $\mathbb{R}^{d\times n}$ to $\mathbb{R}^{d\times n}$. [...] Here, continuity is defined with respect to any entry-wise $\ell^{p}$ norm, $1\leq p<\infty$.
```

## Remarks

- Permutation equivariance is a symmetry of the target, not of the architecture: a transformer block is itself permutation equivariant, so without positional encodings it cannot represent a target that breaks the symmetry. The assumption therefore restricts the target and the architecture together.
- The class is strictly smaller than the class of [[Continuous target on a compact domain]]: it gives up arbitrary maps on a compact domain for equivariance, and in exchange the domain can be all of $\mathbb{R}^{d\times n}$ because the support is compact.
- Trainable positional encodings remove the equivariance restriction on the target side; see Theorem 3 of [[yun2020transformers]].
