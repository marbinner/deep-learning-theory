---
type: result
summary: For an adaptive optimizer whose preconditioner is not a multiple of the identity, no L2 coefficient makes the L2-regularized and the weight-decayed runs equivalent; for SGD the two are equivalent up to a rescaling by the learning rate.
rigor: proved
kind: proposition
provenance: published
source: "[[loshchilov2019decoupled]]"
locator: "Propositions 1-3"
about: ["[[Adaptive gradient methods]]"]
uses: ["[[Adam]]", "[[AdamW]]", "[[Weight decay (definition)]]"]
assumes: ["[[Adam]]"]
independent-of: [data, target, architecture, initialization]
shows: ["[[Implicit bias]]"]
review: draft
---

[[loshchilov2019decoupled]] show that the equivalence of L2 regularization and weight decay breaks for adaptive optimizers. For standard [[Stochastic gradient descent (definition)|SGD]] with base learning rate $\eta_{\mathrm{base}}$, weight decay $\lambda$ and the L2 coefficient $\lambda' = \lambda / \eta_{\mathrm{base}}$ give the same iterates (Proposition 1). For an adaptive optimizer $O$ whose iterates are $\theta_{t+1} \leftarrow \theta_t - \eta_{\mathrm{base}} M_t \nabla f_t(\theta_t)$ without weight decay and $\theta_{t+1} \leftarrow (1 - \lambda)\theta_t - \eta_{\mathrm{base}} M_t \nabla f_t(\theta_t)$ with it, with a preconditioner $M_t$ that is not a multiple of the identity, there is no L2 coefficient $\lambda'$ that makes the two runs equivalent (Proposition 2): the gradient of the L2 regularizer is scaled by the preconditioner along with the gradient of the loss, so weights with large typical gradient magnitude are regularized by a smaller relative amount than the others. For the special case of a fixed diagonal preconditioner $\operatorname{diag}(s)^{-1}$, weight decay is equivalent to L2 regularization with the penalty rescaled coordinate-wise by $\sqrt{s_i}$ (Proposition 3). The source's [[AdamW]] decouples the weight decay step from the adaptive gradient mechanism, which restores the equivalence of the decay rate and the learning rate.

```quote
Let $O$ denote an optimizer that has iterates $\bm{\theta}_{t+1}\leftarrow\bm{\theta}_{t}-\alpha\mathbf{M}_{t}\nabla f_{t}(\bm{\theta}_{t})$ when run on batch loss function $f_{t}(\bm{\theta})$ without weight decay, and $\bm{\theta}_{t+1}\leftarrow(1-\lambda)\bm{\theta}_{t}-\alpha\mathbf{M}_{t}\nabla f_{t}(\bm{\theta}_{t})$ when run on $f_{t}(\bm{\theta})$ with weight decay, respectively, with $\mathbf{M}_{t}\neq k\mathbf{I}$ (where $k\in\mathbb{R}$). Then, for $O$ there exists no L2 coefficient $\lambda^{\prime}$ such that running $O$ on batch loss $f^{\text{reg}}_{t}(\bm{\theta})=f_{t}(\bm{\theta})+\frac{\lambda^{\prime}}{2}\left\lVert\bm{\theta}\right\rVert_{2}^{2}$ without weight decay is equivalent to running $O$ on $f_{t}(\bm{\theta})$ with decay $\lambda\in\mathbb{R}^{+}$.
```

> [!notation]
> - $\eta_{\mathrm{base}}$ — the base learning rate; the source writes it `$\alpha$`.
> - $M_t$ — the preconditioner matrix of the adaptive optimizer; the source writes it `$\mathbf{M}_{t}$`.
> - $s_i$ — the inverse preconditioner of coordinate $i$; the source writes it `$s_{i}$`.

## Proof

The source proves the three propositions in its Appendix A: Proposition 1 by writing out the iterates of both runs; Proposition 2 by showing that the equivalence would force the preconditioner to be a multiple of the identity; Proposition 3 by writing out the iterates with the fixed diagonal preconditioner.

## Remarks

- Proposition 3 is for a fixed preconditioner; practical adaptive methods change the preconditioner at every step, and the source says the proposition still gives intuition about the equivalent loss of each step.
- The result is about the equivalence of the two regularizers, not about which of them generalizes better; the source's experiments compare the two on standard benchmarks and report that decoupled weight decay improves over L2 regularization with Adam.
- The source writes the preconditioner `$\mathbf{M}_{t}$`, the inverse preconditioner `$s_{i}$` and the weight decay `$\lambda$`; this wiki declares $M_t$ and $s_i$ here and writes the weight decay as in [[Weight decay]].