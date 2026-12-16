---
type: result
summary: Under regularity, full-rank tangent-kernel and random-initialization conditions, a sufficiently wide fully connected network trained by gradient descent satisfies monotonic linear interpolation with high probability.
rigor: proved
kind: theorem
provenance: published
source: "[[lucas2021analyzing]]"
locator: "Theorem 8, Appendix D.1"
assumes: ["[[Fully connected network with equal hidden widths growing without bound]]", "[[Full-rank tangent kernel with finite singular values]]", "[[Training inputs lie in a compact set and are pairwise distinct]]", "[[Activation is finite at zero with bounded Lipschitz derivative]]", "[[Random initialization of the network]]", "[[Mean squared error]]", "[[Gradient descent with a learning rate inversely proportional to width and below the critical value]]", "[[Width above a problem-dependent threshold]]"]
independent-of: [target]
uses: ["[[Monotonic linear interpolation (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Monotonic linear interpolation]]"]
shows: ["[[Monotonic linear interpolation]]"]
review: draft
---

Consider a [[Multilayer perceptron|fully connected network]] with equal hidden widths $m$, loss on the training inputs equal to the [[Mean squared error]], and the four conditions of [[lucas2021analyzing]], Appendix D.1: equal hidden widths tending to infinity, a [[Full-rank tangent kernel with finite singular values|full-rank tangent kernel with finite singular values]], inputs in a compact set with no duplicates, and an [[Activation is finite at zero with bounded Lipschitz derivative|activation finite at zero with bounded Lipschitz derivative]]. For every $\delta > 0$ and every $\eta_0 < \eta_{\mathrm{critical}}$, there exists $M$ such that for every $m > M$, with probability at least $1-\delta$ over [[Random initialization of the network|random initialization]], [[Stochastic gradient descent (definition)|gradient descent]] with learning rate $\eta = \eta_0/m$ satisfies

$$\mathcal{L}(\theta_{\alpha_2}) \le \mathcal{L}(\theta_{\alpha_1}) \qquad \text{for all } 0 \le \alpha_1 < \alpha_2 < 1 .$$

```quote
Assume conditions 1-4 above. For all $\delta>0$ and $\eta_{0}<\eta_{\textrm{critical}}$, there exists $M\in\mathbb{N}$ such that for every $m>M$, with probability at least $1-\delta$ over random initialization, gradient descent with learning rate $\eta=\eta_{0}/m$ satisfies,

$$\mathcal{L}(\bm{\theta}_{\alpha_{2}})-\mathcal{L}(\bm{\theta}_{\alpha_{1}})\leq 0,$$

for all $\alpha_{2}>\alpha_{1}\in[0,1)$.
```

> [!notation]
> - $\alpha_1, \alpha_2$ — two interpolation coefficients with $\alpha_1 < \alpha_2$.
> - $\delta$ — the failure probability of the high-probability guarantee.
> - $\eta_0$ — the width-independent scale of the learning rate.
> - $M$ — the width threshold above which the guarantee holds.

## Proof

Theorem 8 is proved in Appendix D.1 of [[lucas2021analyzing]]. The source first uses results of Lee et al. (2019) to ensure that the Jacobian is locally Lipschitz in a neighborhood of the initialization and that gradient descent with learning rate $\eta_0/m$ finds a solution at distance $O(m^{-1/2})$ from the initialization. Expanding the loss along the line $\theta_\alpha$ in powers of $\alpha$, convexity of the squared loss makes the first-order term non-positive, and the bound on the movement together with the bounded average Jacobian and Hessian makes the second-order terms smaller than it for $m$ above a threshold. The source also proves the convex-landscape lemma that motivates the argument (Lemma 7).

## Remarks

- The theorem is a sufficient condition in the lazy-training regime: the width $m$ must be large, the learning rate must be scaled as $\eta_0/m$, and probability is over the random initialization.
- The source notes that the theorem relies on the analysis of Lee et al. (2019); $M$ is existential and $\delta$ is arbitrary, while $\eta_{\mathrm{critical}}$ is explicitly defined as $2/(\lambda_{\min}+\lambda_{\max})$ from the tangent kernel (Appendix D.1, assumption 2 and Theorem 8).
- It does not state necessary conditions: [[Large learning rates adaptive optimizers and batch normalization can break monotonic linear interpolation]] reports networks of finite width violating the property under other training choices.
