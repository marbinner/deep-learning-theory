---
type: result
summary: Feed-forward ReLU networks whose affine layers all have spectral norm at most one are dense in the vector-valued 1-Lipschitz class on every compact set; the absolute value is approximated, not represented.
rigor: proved
kind: theorem
provenance: published
source: "[[murari2026universal]]"
locator: "Corollary 4.2"
assumes: ["[[Target is a vector-valued 1-Lipschitz map on a compact set]]", "[[Every layer of the network is nonexpansive]]", "[[Spectral normalization]]"]
independent-of: [data, initialization, objective, algorithm, regime]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target $f^\star$ be a vector-valued 1-Lipschitz map on a compact set $Q \subset \mathbb{R}^{d}$ (in the sense of [[Target is a vector-valued 1-Lipschitz map on a compact set]]), and let the approximating family be the feed-forward [[Rectified linear activation|ReLU]] networks of arbitrary finite width and depth whose affine layers have spectral norm at most one — the [[Spectral normalization|spectrally constrained]] class. Then for every $\varepsilon > 0$ there is such a network whose uniform distance to $f^\star$ on $Q$ is less than $\varepsilon$.

```quote
Let $\mathcal{F}(n,m)$ denote the family of feedforward $\mathrm{ReLU}$ networks with arbitrary finite width and depth, whose affine layers satisfy the spectral norm constraint $\|W\|_{2}\leq 1$. Then, for every compact set $K\subset\mathbb{R}^{n}$, every $f\in\operatorname{Lip}_{1}(K;\mathbb{R}^{m})$, and every $\varepsilon>0$, there exists $N\in\mathcal{F}(n,m)$ such that $$\sup_{x\in K}\|N(x)-f(x)\|_{2}<\varepsilon.$$
```

> [!notation]
> - $\varepsilon$ — the approximation accuracy; the source writes it with the Greek letter epsilon.
> - $N$ — the network of the family that approximates the target; the source writes it with the capital letter N.

## Proof

The source's Section 4 and Appendix A: the class contains the affine nonexpansive maps and is closed under composition by construction; the absolute value is approximated uniformly on compact sets by spectrally constrained ReLU networks, which is the weakened form of the structural property that the other four architectures satisfy exactly; the abstract theorem's weaker version then applies.

## Remarks

- The class differs from the four of [[Nonexpansive residual, GroupSort, spline and absolute-value networks approximate every vector-valued Lipschitz function]] in one property: the rectified linear activation cannot represent the scalar absolute value exactly, only approximate it, so the network approximates the absolute value as well as the target.
- For this reason the source excludes the class from its quantitative theorem: the extra approximation error must be accounted for in the width and depth bounds, and none is proved here.
- Every network of the class is 1-Lipschitz in the Euclidean norm, so its intermediate representations move by at most the movement of the input; the constraint is layerwise and enforced by [[Spectral normalization|spectral normalization]] of the weight matrices.