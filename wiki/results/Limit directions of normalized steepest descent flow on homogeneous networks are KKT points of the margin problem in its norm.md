---
type: result
summary: Once the training loss is small, normalized steepest descent flow in any norm drives a homogeneous network, ReLU networks included, towards stationary points of the maximum-margin problem in that norm.
rigor: proved
kind: theorem
provenance: published
source: "[[gronich2026implicit]]"
locator: "Theorem 3.1; Theorem C.9 and Lemma C.10 for the loss, the norm and the margin"
assumes: ["[[Homogeneous network]]", "[[Locally Lipschitz network output with a chain rule]]", "[[Log-concave loss with an exponential tail]]", "[[No explicit regularization]]", "[[Normalized steepest descent flow in a norm]]", "[[Training loss below the separation threshold]]", "[[Infinite training time]]"]
independent-of: [data, target, initialization]
uses: ["[[Maximum-margin problem for homogeneous networks in a general norm]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Optimizer-dependent implicit bias]]", "[[Steepest descent under a norm]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L \ge 1$ with a [[locally Lipschitz network output with a chain rule]], trained on labelled examples $(x_i, y_i)$ with $y_i \in \{-1, 1\}$ and a [[log-concave loss with an exponential tail]], by [[normalized steepest descent flow in a norm]] $\lVert \cdot \rVert$. Suppose that at some time $t_0$ the [[Training loss below the separation threshold|training loss is below the loss of one example at margin zero]]. Then:

- The training loss tends to zero. With the learning rate $\eta(t)$ at time $t$, the parameters grow without bound with $\lVert \theta_t \rVert / \int_0^t \eta(s) \, \mathrm{d}s \to 1$, and the smallest margin of the normalized parameters, $\min_i q_i(\theta_t / \lVert \theta_t \rVert)$, converges to a positive number.
- Every limit point of $\theta_t / \lVert \theta_t \rVert$ is the direction of a Karush–Kuhn–Tucker point of the [[Maximum-margin problem for homogeneous networks in a general norm|maximum-margin problem in the same norm]].

The convergence of the direction is not assumed. The theorem is about the limit $t \to \infty$.

```quote
Let $\bm{\theta}_{t}$ be a trajectory of normalized steepest descent with respect to a norm $\left\lVert\cdot\right\rVert$ (Equation (3)). Assume (M1-Weak), (M2). Additionally assume that $\int_{0}^{\infty}\eta(t)dt=\infty$ and that there exists $t_{0}\geq 0$ such that $\mathcal{L}(\bm{\theta}_{t_{0}})<1$. Then, any limit point $\bar{\bm{\theta}}$ of $\frac{\bm{\theta}_{t}}{\left\lVert\bm{\theta}_{t}\right\rVert}$ is the direction of a KKT point of Problem (11) with the same norm $\left\lVert\cdot\right\rVert$.
```

## Proof

In the source, Theorem C.9, Lemma C.10 and Theorem C.11, along the lines of Tsilivis et al. (2025), from which the source says the theorem also follows by a change of time. A smoothed version of the margin of the normalized parameters never decreases after $t_0$. It is bounded, so its growth has to stop, and the growth is what pays for every misalignment between the parameters and the negative gradient. So the two align along a sequence of times that approaches each limit point, and the alignment gives the first-order conditions.

## Remarks

- ReLU networks without bias terms are covered. The source asks that the output be locally Lipschitz and piecewise smooth in a technical sense that gives the chain rule (Appendix A).
- There is no momentum here. For the optimizers with momentum the source has to assume that the direction converges: [[A converging run of Muon or momentum steepest descent points to a KKT point of the margin problem in its own norm]].
- With the Euclidean norm the path is that of gradient flow, which [[Gradient flow on homogeneous networks converges to a KKT point of the maximum-margin problem]] treats for the exponential loss.
- **The threshold.** The source writes the condition on the training loss as `L < 1`. That is the loss of one example at margin zero for the exponential loss. Its proof uses the condition in the form given here, a positive smoothed margin at $t_0$, and its Section 2.3 also names the loss of one example at margin zero as the threshold. For the logistic loss the threshold is $\log 2$ and not one: a single example with a slightly negative margin has a loss below one and is not classified correctly.
