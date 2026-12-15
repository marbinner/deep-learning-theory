---
type: result
summary: Nonexpansive residual, GroupSort, deep spline and absolute-value networks are dense in the vector-valued 1-Lipschitz class on every compact set, in the uniform norm.
rigor: proved
kind: theorem
provenance: published
source: "[[murari2026universal]]"
locator: "Corollary 4.1"
assumes: ["[[Target is a vector-valued 1-Lipschitz map on a compact set]]"]
independent-of: [data, initialization, objective, algorithm, regime]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target $f^\star$ be a vector-valued 1-Lipschitz map on a compact set $Q \subset \mathbb{R}^{d}$ (in the sense of [[Target is a vector-valued 1-Lipschitz map on a compact set]]), and let the approximating family be any one of the four architectures of the source: nonexpansive residual networks, which alternate affine nonexpansive maps with residual blocks of the gradient-step form $x \mapsto x - W^\top \varphi(Wx + b)$ with spectral norm of $W$ at most $\sqrt{2}$; GroupSort networks, whose activations sort and interleave the coordinates of a block; deep spline networks, whose coordinatewise activations are continuous piecewise-affine with slopes of absolute value at most one; and absolute-value networks, whose hidden activation is the coordinatewise map $x \mapsto |x|$. Every layer of each of the three feed-forward families is an affine map of spectral norm at most one followed by a 1-Lipschitz activation; in a residual network the affine maps are nonexpansive and each residual block is nonexpansive in itself, although a block is not an affine map followed by an activation. And for every $\varepsilon > 0$ there is a network of the architecture whose uniform distance to $f^\star$ on $Q$ is less than $\varepsilon$.

```quote
Let $\mathcal{C}\in\{\mathcal{R},\mathcal{G},\mathcal{P},\mathcal{A}\}$. For every $n,m\geq 1$, compact $K\subset\mathbb{R}^{n}$, $f\in\mathrm{Lip}_{1}(K;\mathbb{R}^{m})$, and $\varepsilon>0$, there exists $N\in\mathcal{C}(n,m)$ such that $$\sup_{x\in K}\|N(x)-f(x)\|_{2}<\varepsilon.$$
```

> [!notation]
> - $\mathcal{R}$, $\mathcal{G}$, $\mathcal{P}$, $\mathcal{A}$ — the four architecture classes of the source: residual, GroupSort, spline and absolute-value networks; the source writes them with script letters R, G, P and A.
> - $\varepsilon$ — the approximation accuracy; the source writes it with the Greek letter epsilon.

## Proof

The source's Section 4: each of the four classes is checked to satisfy the four structural properties of [[A family of nonexpansive maps with the four structural properties is a universal approximator of vector-valued Lipschitz functions]] — affine nonexpansive maps, exact representation of the scalar absolute value, closure under composition, and parallel compositions on compact sets — and the abstract theorem then applies.

## Remarks

- The four architectures realise the scalar absolute value exactly, in four different ways: for the spline and absolute-value networks it is an admissible activation, for the residual networks it is an admissible residual block followed by a factor $-1$, and for GroupSort it is a MaxMin activation between two affine maps of operator norm one; the quantitative theorem of [[A nonexpansive network approximates a vector-valued Lipschitz target with error at most two radii plus a term over the square root of the depth]] covers all four, since all four represent it exactly ([[murari2026universal]], Section 4, "Absolute-value representation").
- The result is qualitative: no width or depth bound is stated in the corollary.
- The Lipschitz constraint is layerwise, so every network of the four classes is 1-Lipschitz in the Euclidean norm and its intermediate representations move by at most the movement of the input.