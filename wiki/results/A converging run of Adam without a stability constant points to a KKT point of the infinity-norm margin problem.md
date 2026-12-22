---
type: result
summary: If the direction of a smooth homogeneous network converges with a positive margin under Adam with no constant in its denominator, the limit is a stationary point of the maximum-margin problem in the infinity norm.
rigor: proved
kind: theorem
provenance: published
source: "[[gronich2026implicit]]"
locator: "Theorems 3.5 and 3.6"
assumes: ["[[Homogeneous network continuously differentiable in its parameters]]", "[[Log-concave loss with an exponential tail]]", "[[No explicit regularization]]", "[[Adam flow without a stability constant]]", "[[Learning rate that vanishes faster than a power set by the homogeneity but has an infinite integral]]", "[[Every coordinate of the gradient is nonzero at the start of Adam]]", "[[Normalized parameters converge to a direction of positive margin]]", "[[Infinite training time]]"]
independent-of: [data, target]
uses: ["[[Maximum-margin problem for homogeneous networks in a general norm]]", "[[Muon]]", "[[Induced operator norm]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of homogeneous networks]]"]
review: draft
---

Let $\Phi$ be a [[Homogeneous network continuously differentiable in its parameters|homogeneous network that is continuously differentiable in its parameters]], trained on labelled examples $(x_i, y_i)$ with $y_i \in \{-1, 1\}$ and a [[log-concave loss with an exponential tail]]. Train it by [[Adam flow without a stability constant]], with a [[Learning rate that vanishes faster than a power set by the homogeneity but has an infinite integral|learning rate that vanishes fast enough but has an infinite integral]] and with [[Every coordinate of the gradient is nonzero at the start of Adam|no coordinate of the gradient at zero when training starts]].

Assume that the run converges in direction: [[Normalized parameters converge to a direction of positive margin|the normalized parameters converge to a direction $\bar\theta$ of positive margin]]. Then some positive multiple of $\bar\theta$ satisfies the Karush–Kuhn–Tucker conditions of the [[Maximum-margin problem for homogeneous networks in a general norm|maximum-margin problem in the $\ell_\infty$ norm]],

$$\min_{\theta} \frac{1}{2} \lVert \theta \rVert_\infty^2 \quad \text{such that} \quad q_i(\theta) \ge 1 \text{ for every } i .$$

If [[Muon]], with exact orthogonalization, trains the weight matrices with learning rate $\eta_{\mathrm{M}} \, \eta(t)$ and Adam trains the vector $\vartheta$ of the remaining parameters with learning rate $\eta_{\mathrm{A}} \, \eta(t)$, the same holds with the norm

$$\max \Bigl\{ \frac{\eta_{\mathrm{A}}}{\eta_{\mathrm{M}}} \, \max_l \lVert W^{(l)} \rVert_{\ell_2 \to \ell_2} , \; \lVert \vartheta \rVert_\infty \Bigr\} .$$

The theorem is about the limit $t \to \infty$. It gives no rate and says nothing about a finite time.

> [!notation]
> - $\eta_{\mathrm{M}}$ — the constant factor of the learning rate of Muon.
> - $\eta_{\mathrm{A}}$ — the constant factor of the learning rate of Adam.
> - $\vartheta$ — the vector of the parameters that are not in a weight matrix.

```quote
Let $\bm{\theta}_{t}$ be a trajectory of Adam with $c_{1}\geq c_{2}$ (Equation (8)). Under Assumptions (M1), (M2), (LR-Adam), (T1), (T2), (A1), the limit point $\bar{\bm{\theta}}$ of $\frac{\bm{\theta}_{t}}{\left\lVert\bm{\theta}_{t}\right\rVert}$ is the direction of a KKT point of Problem (11) with $\left\lVert\cdot\right\rVert=\left\lVert\cdot\right\rVert_{\infty}$.
```

## Proof

In the source, Theorems C.30 and C.31. Adam is not steepest descent on a moving average, because its update is a ratio of two averages. The source shows that on every coordinate where the gradient is not negligible the ratio tends to the sign of the gradient, and that on average over time no coordinate moves faster than the learning rate. The run is then almost [[Sign descent (definition)|sign descent]], which is steepest descent in the $\ell_\infty$ norm.

## Remarks

- The convergence of the direction is assumed, and the source names a proof of it as an open question.
- **The missing constant decides the norm.** In a run that goes on for ever the gradient falls below any fixed constant in Adam's denominator, and from then on the constant sets the scale of every coordinate alike. For a linear predictor the limit is then the $\ell_2$ maximum-margin direction: [[Full-batch Adam with a stability constant converges to the Euclidean maximum-margin direction on separable data]]. For homogeneous networks, the source reports that an earlier paper found a bias towards the $\ell_2$ margin, for Adam with the constant and without the average of the gradient. The $\ell_\infty$ answer is an idealization of a run that stops while its gradients are still far above the constant.
- A linear predictor is the case $L = 1$, where the problem is convex and the limit has the largest $\ell_\infty$ margin. That is in general not the $\ell_2$ maximum-margin direction, which fits the observation that [[Adam on separable data does not converge to the maximum-margin direction]]. That run used finite steps, so the theorem does not cover it, and a later paper disputes the observation (see the remarks on [[Full-batch Adam with a stability constant converges to the Euclidean maximum-margin direction on separable data|the theorem for Adam with the constant]]).
- The condition on the learning rate and the smoothness of the network are the same as for [[A converging run of Muon or momentum steepest descent points to a KKT point of the margin problem in its own norm|Muon]], and so are the extension to networks that are not smooth and its limits.
