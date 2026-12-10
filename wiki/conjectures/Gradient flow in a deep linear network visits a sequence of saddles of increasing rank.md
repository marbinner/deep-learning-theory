---
type: conjecture
summary: From a vanishing initialization, gradient flow over a deep linear network is conjectured to pass through a sequence of saddles of increasing rank before it reaches a global minimum.
status: open
provenance: published
source: "[[jacot2022saddle]]"
locator: "Conjecture 3"
assumes: ["[[Deep linear network (definition)]]", "[[Convex cost on the matrix computed by the network]]", "[[Gradient flow (definition)]]", "[[Initialization at a vanishing scale]]"]
independent-of: [data, target, regime]
about: ["[[Saddle-to-saddle dynamics]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let a [[Deep linear network (definition)|deep linear network]] of depth $L$ and width $w$ be trained by [[Gradient flow (definition)|gradient flow]] on a loss $\mathcal{L}(\theta) = C(A_\theta)$ under a [[Convex cost on the matrix computed by the network|convex cost on the matrix it computes]], from an [[Initialization at a vanishing scale|initialization at a vanishing scale]] $\alpha$.

Then, with probability one, there are $J + 1$ critical points $\vartheta_0 = 0, \vartheta_1, \ldots, \vartheta_J$ of $\mathcal{L}$ and $J$ gradient flow paths, the $k$-th running from $\vartheta_{k-1}$ to $\vartheta_k$, such that the trajectory from the initialization at scale $\alpha$, followed at suitably rescaled times, converges as $\alpha \to 0$ to the concatenation of the paths. For each $k < J$ the $k$-th path and the critical point $\vartheta_k$ are, up to a rotation, the inclusion of a path and of a local minimum of a network of width $k$, so the sequence visits matrices of increasing rank and ends at a global minimum or at a point at infinity.

```quote
With probability $1$, there exist $K+1$ critical points $\vartheta^{0},\dots,\vartheta^{K}\in\mathbb{R}^{P_{L,w}}$ (with $\vartheta^{0}=0$) and $K$ gradient flow paths $\theta^{1},\ldots,\theta^{K}:\mathbb{R}\to\mathbb{R}^{P_{L,w}}$ connecting the critical points (i.e. $\lim_{t\to-\infty}\theta^{k}(t)=\vartheta^{k-1}$ and $\lim_{t\to+\infty}\theta^{k}(t)=\vartheta^{k}$) such that the path $\theta_{\alpha}(t)$ converges as $\alpha\to 0$ to the concatenation of $\theta^{1}(t),\dots,\theta^{K}(t)$ in the following sense: for all $k<K$, there exist times $t_{\alpha}^{k}$ (which depend on $\theta_{0}$) such that [...] Furthermore, for all $k<K$, there is a deterministic path $\underline{\theta}^{k}(t)$ and a local minimum $\underline{\vartheta}^{k}$ of a width-$k$ network such that for some rotation $R$ (which depends on $\theta_{0}$), $\theta^{k}(t)=RI^{(k\to w)}(\underline{\theta}^{k}(t))$ and $\vartheta^{k}=RI^{(k\to w)}(\underline{\vartheta}^{k})$ for all $k$ and $t$.
```

> [!notation]
> - $\vartheta_k$ — the $k$-th critical point that the trajectory visits, with $\vartheta_0$ the origin.
> - $J$ — the number of jumps of the limiting process.

## Remarks

- The source writes the number of paths as `K`, the critical points as `\vartheta^{k}` and the paths as `\theta^{k}`. The wiki keeps $K$ for a kernel.
- The only jump that is proved is the first, from the origin to a rank-one saddle: see [[Gradient flow escapes the origin of a deep linear network along a rank-one path]]. The source supports the rest with numerical experiments on a matrix completion task, where the training loss shows one plateau per visited saddle.
- The source states what a proof of the later jumps would need: that the trajectory approaches each later saddle along a direction that is not bad, and an analysis of the local structure of a rank-one saddle, whose Hessian is not null (Section 5.5).
- For a loss such as the cross-entropy the last critical point may be at infinity rather than a finite global minimum; the source states the conjecture for both and then restricts its discussion to the case of a finite global minimum (Section 5.2).
- The source proves that each visited critical point and path is balanced, that is, its weight matrices satisfy $W^{(l)} W^{(l)\top} = W^{(l+1)\top} W^{(l+1)}$ (Remark 4).
