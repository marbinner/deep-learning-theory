---
type: result
summary: "For an atomically Lipschitz ReLU network with L_infinity budget kappa, the derivative of its restriction to every line of direction infinity norm one has intrinsic variability at most two kappa."
rigor: proved
kind: theorem
provenance: published
source: "[[huster2018limitations]]"
locator: "Theorem 4.1"
assumes: ["[[Atomically Lipschitz ReLU network]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
uses: ["[[Intrinsic variability]]"]
quantity: ["[[Intrinsic variability]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f \in \mathcal{A}_\kappa^\infty$ be an atomically Lipschitz ReLU network ([[Atomically Lipschitz ReLU network]]), a scalar-valued function $f:\mathbb{R}^d\to\mathbb{R}$ of at least two affine layers whose product of induced infinity norms of its weight matrices is at most $\kappa$. For every direction $v \in \mathbb{R}^d$ with $\lVert v \rVert_\infty = 1$ and every point $u \in \mathbb{R}^d$, let $h(s) = f(u + s v)$ for $s \in \mathbb{R}$ be the restriction of $f$ to the line through $u$ in direction $v$. Then the [[Intrinsic variability]] of the derivative of $h$ is at most $2\kappa$:

$$\mathrm{IV}(h') \le 2\kappa.$$

```quote
Let $f\in\mathcal{A}_{k}^{\infty}$ be a scalar-valued function $f:\mathbb{R}^{d}\rightarrow\mathbb{R}$. Let $h_{W_{0},b_{0}}=f\circ l_{W_{0},b_{0}}$ where $W_{0}\in\mathbb{R}^{d\times 1}$, $b_{0}\in\mathbb{R}^{d}$ and $\|W_{0}\|_{\infty}=1$. For any selection of $W_{0}$ and $b_{0}$, $$I(h_{W_{0},b_{0}}^{\prime})\leq 2k.$$ (15)
```

> [!notation]
> - $v$ — the direction vector of the line, with induced infinity norm one; the source writes it $W_0$.
> - $u$ — the base point of the line; the source writes it $b_0$.
> - $s$ — the scalar parameter along the line.
> - $h$ — the restriction $h(s) = f(u + s v)$ of $f$ to the line.

## Proof

The source's Appendix A.4: the line map is added as a zeroth layer of the network. Each unit of the zeroth layer has a constant derivative of absolute value at most one, so the intrinsic variability of that derivative is at most two; the source's Lemmas 1 and 2 show that intrinsic variability of the derivative does not increase under a linear combination and under the ReLU, and recursion over the layers gives $\mathrm{IV}(h') \le 2\prod_{l=1}^{L}\lVert W^{(l)}\rVert_\infty \le 2\kappa$.

## Remarks

- The source writes the budget as $k$, the class as `\mathcal{A}_{k}^{\infty}`, the line map as $l_{W_0,b_0}$ with $W_0\in\mathbb{R}^{d\times 1}$ and $b_0\in\mathbb{R}^d$, and the restricted function as $h_{W_0,b_0}$; this note writes $\kappa$, $\mathcal{A}_\kappa^\infty$, and the line as $s\mapsto u+s v$.
- The theorem bounds the intrinsic variability of the slope along every line, not only the Lipschitz constant. For the slope of the absolute value function the intrinsic variability is $4$, so the absolute value requires $\kappa \ge 2$ (Section 4.2 and Eq. (8)).
- The source notes that because $\lVert W\rVert_2 \le \lVert W\rVert_\infty$, the limitation also applies to the atomic $L_2$ class; it is specific to the atomic product bound and the source's paired-layer method can exceed $2\kappa$ (Section 4.2 and Section 5).
