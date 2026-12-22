---
type: result
summary: If the direction of a smooth homogeneous network converges with a positive margin under Muon, Signum or gradient descent with momentum, the limit is a stationary point of the maximum-margin problem in the optimizer's norm.
rigor: proved
kind: theorem
provenance: published
source: "[[gronich2026implicit]]"
locator: "Theorem 3.2, Corollaries 3.3 and 3.4"
assumes: ["[[Homogeneous network continuously differentiable in its parameters]]", "[[Log-concave loss with an exponential tail]]", "[[No explicit regularization]]", "[[Momentum steepest descent flow in a norm]]", "[[Learning rate that vanishes faster than a power set by the homogeneity but has an infinite integral]]", "[[Normalized parameters converge to a direction of positive margin]]", "[[Infinite training time]]"]
independent-of: [data, target, initialization]
uses: ["[[Maximum-margin problem for homogeneous networks in a general norm]]", "[[Muon]]", "[[Induced operator norm]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of homogeneous networks]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Let $\Phi$ be a [[Homogeneous network continuously differentiable in its parameters|homogeneous network that is continuously differentiable in its parameters]], trained on labelled examples $(x_i, y_i)$ with $y_i \in \{-1, 1\}$ and a [[log-concave loss with an exponential tail]]. Train it by [[momentum steepest descent flow in a norm]] $\lVert \cdot \rVert$, normalized or not, with a [[Learning rate that vanishes faster than a power set by the homogeneity but has an infinite integral|learning rate that vanishes fast enough but has an infinite integral]].

Assume that the run converges in direction: [[Normalized parameters converge to a direction of positive margin|the normalized parameters converge to a direction $\bar\theta$ of positive margin]]. Then $\bar\theta$ is the direction of a Karush–Kuhn–Tucker point of the [[Maximum-margin problem for homogeneous networks in a general norm|maximum-margin problem in the same norm]]: there is a $\kappa > 0$ such that $\kappa \bar\theta$ satisfies the first-order conditions of

$$\min_{\theta} \frac{1}{2} \lVert \theta \rVert^2 \quad \text{such that} \quad q_i(\theta) \ge 1 \text{ for every } i .$$

The norm is the one that the optimizer uses for its steps:

- [[Muon]] on every weight matrix, with exact orthogonalization and one learning rate: the largest [[Induced operator norm|spectral norm]] of a weight matrix, $\max_l \lVert W^{(l)} \rVert_{\ell_2 \to \ell_2}$.
- Signum, sign descent on the momentum: the $\ell_\infty$ norm.
- Muon on the weight matrices and Signum on the vector $\vartheta$ of the remaining parameters: $\max \bigl\{ \max_l \lVert W^{(l)} \rVert_{\ell_2 \to \ell_2}, \, \lVert \vartheta \rVert_\infty \bigr\}$.
- Gradient descent with momentum: the Euclidean norm.

The theorem is about the limit $t \to \infty$. It gives no rate and says nothing about a finite time.

> [!notation]
> - $\kappa$ — the factor by which the limit direction is scaled to satisfy the constraints.
> - $\vartheta$ — the vector of the parameters that are not in a weight matrix.

```quote
Let $\bm{\theta}_{t}$ be a trajectory of normalized or unnormalized momentum steepest descent with respect to a norm $\left\lVert\cdot\right\rVert$ (Equation (6) or (5)). Under Assumptions (M1), (M2), (LR-MSD), (T1), (T2), the limit point $\bar{\bm{\theta}}$ of $\frac{\bm{\theta}_{t}}{\left\lVert\bm{\theta}_{t}\right\rVert}$ is the direction of a KKT point of Problem (11) with the norm $\left\lVert\cdot\right\rVert$. [...] If $\bm{\theta}=(W_{1},...,W_{K})$ is a collection of matrices and Muon is run on each matrix simultaneously with the same schedule $\eta(t)$, then Muon is a case of normalized momentum steepest descent with $\left\lVert\cdot\right\rVert={\left\lVert\cdot\right\rVert}_{\mathrm{msp}}$, and the statement of Theorem 3.2 holds.
```

## Proof

In the source, Theorem C.21, which implies Theorem 3.2, and Corollaries C.28 and C.29. Because the learning rate vanishes, the gradient changes little, in relative terms, over the memory of the momentum. So the momentum becomes parallel to the gradient, up to coordinates that are small compared with the whole gradient, and the run is almost steepest descent. Together with the positive margin this makes the loss tend to zero and the parameters grow without bound. The parameters and the negative gradient then align, in the sense of the norm and its dual, and this alignment gives the first-order conditions of the problem.

## Remarks

- The convergence of the direction is assumed. The source names a proof of it for Adam and Muon as an open question.
- For a linear predictor the problem is convex, so the limit has the largest margin in the norm. For a deeper network the limit is a stationary point and need not have the largest margin.
- ReLU networks are not covered. The source extends the theorem to networks that are only locally Lipschitz if the normalized gradient of the output on every example converges too (Section 4). It says that this condition appears to be violated in its own ReLU runs on MNIST.
- [[Muon]] as it is used approximates the orthogonalization by a few Newton–Schulz iterations and takes finite steps. The theorem covers neither.
- The same problem in the Euclidean norm describes the limit points of gradient flow, there without assuming that the direction converges: [[Gradient flow on homogeneous networks converges to a KKT point of the maximum-margin problem]].
