---
type: result
summary: Under smoothness, a learning rate below the stability threshold, a Kurdyka-Lojasiewicz condition and a start near a global minimizer, label-noise SGD reaches an approximate stationary point of a sharpness-penalized loss.
rigor: proved
kind: theorem
provenance: published
source: "[[damian2021label]]"
locator: "Theorem 1"
assumes: ["[[Smooth model output with Lipschitz derivatives]]", "[[Real-valued labels]]", "[[Squared loss]]", "[[Label-noise stochastic gradient descent]]", "[[Learning rate separated from the stability threshold]]", "[[Kurdyka-Lojasiewicz inequality at a global minimum]]", "[[Initialization near a global minimizer]]"]
independent-of: ["data", "regime"]
shows: ["[[Implicit bias]]"]
quantity: ["[[Sharpness-penalizing regularizer of label-noise SGD]]"]
models: []
architectures: []
review: draft
---

Let the model have [[smooth model output with Lipschitz derivatives]], let the labels be real numbers ([[real-valued labels]]), let training use the [[squared loss]] and [[label-noise stochastic gradient descent]] with noise variance $\sigma^2$ and batches of size $B$, and let the learning rate lie below the stability threshold by a fixed relative margin ([[learning rate separated from the stability threshold]]). Assume the [[Kurdyka-Lojasiewicz inequality at a global minimum]], and an [[initialization near a global minimizer]] whose training loss is of the order that the theorem states in terms of the regularization strength. Write $\mathcal{R}$ for the [[sharpness-penalizing regularizer of label-noise SGD]] at that learning rate. Then for any accuracy and radius, if the learning rate and the batch size are chosen so that $\eta\sigma^2/B$ is of the order that the source states in terms of them, there is a number of steps polynomial in their reciprocals such that, with probability at least one minus any chosen failure probability, some iterate lies within the radius of a point at which

$$\left\lVert \nabla_\theta \left( \mathcal{L}(\theta) + \frac{\eta\sigma^2}{B} \mathcal{R}(\theta) \right) \right\rVert \le \frac{\eta\sigma^2}{B} \times \text{the accuracy} .$$

```quote
Assume that $f$ satisfies Assumption 1, $\eta$ satisfies Assumption 2, and $L$ satisfies Assumption 3, i.e. $L(\theta)\leq\mu\|\nabla L(\theta)\|^{1+\delta}$ for $L(\theta)\leq\epsilon_{KL}$. Let $\eta,B$ be chosen such that $\lambda:=\frac{\eta\sigma^{2}}{B}=\tilde{\Theta}(\min(\epsilon^{2/\delta},\gamma^{2}))$, and let $T=\tilde{\Theta}(\eta^{-1}\lambda^{-1-\delta})=\poly(\eta^{-1},\gamma^{-1})$. Assume that $\theta$ is initialized within $O(\sqrt{\lambda^{1+\delta}})$ of some $\theta^{*}$ satisfying $L(\theta^{*})=O(\lambda^{1+\delta})$. Then for any $\zeta\in(0,1)$, with probability at least $1-\zeta$, if $\{\theta_{k}\}$ follows Algorithm 1 with parameters $\eta,\sigma,T$, there exists $k<T$ such that $\theta_{k}$ is an $(\epsilon,\gamma)$-stationary point of $\frac{1}{\lambda}\tilde{L}$.
```

## Proof

In the source, Sections 3 and Appendix B. The proof couples the trajectory to gradient descent on the regularized loss one neighborhood at a time, controls the Ornstein–Uhlenbeck process that the label noise induces, and repeats the coupling along a sequence of reference points until the gradient of the rescaled regularized loss is small.

## Remarks

- The guarantee is about an approximate stationary point of the rescaled regularized loss, not about a minimum: a point at which the gradient of $\mathcal{L}+(\eta\sigma^2/B)\mathcal{R}$ has norm at most $(\eta\sigma^2/B)$ times the accuracy. The source explains why first-order stationarity of the rescaled loss itself cannot be reached.
- The theorem holds for any model with the stated smoothness, whatever its architecture, and for any data and real-valued labels for which a global minimizer with the stated loss exists. It therefore names no one model system or architecture.
- The condition on the initial point is local. The source notes that reaching a zero-loss global minimizer from a random start is available in the kernel regime, and that such a minimizer can generalize poorly.
- The source proves versions for classification with label flipping, for momentum and for arbitrary noise covariances; this note states the regression version.
- The learning rate may approach the stability threshold; the theorem does not cover the edge of stability.