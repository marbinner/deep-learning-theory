---
type: result
summary: On linearly separable data, full-batch Adam with a positive constant in its denominator and a small constant step size converges in direction to the maximum-margin classifier, as gradient descent does.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2022does]]"
locator: "Theorem 4; Appendix C.1 for the step size and Theorem 6 for every data set"
assumes: ["[[Linearly separable data]]", "[[Linear predictor]]", "[[Locally smooth exponential-tailed loss]]", "[[No explicit regularization]]", "[[Full-batch training]]", "[[Adam]]", "[[Infinite training time]]"]
independent-of: [initialization]
uses: ["[[Maximum-margin classifier]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Optimizer-dependent implicit bias]]"]
review: draft
---

Let the training data be [[linearly separable data]], and train a [[linear predictor]] on a [[locally smooth exponential-tailed loss]] with [[Adam]] and [[full-batch training]]. The denominator of the step contains a constant $\xi > 0$, the decay rates satisfy $\beta_1^4 < \beta_2 < 1$, and the step size $\eta$ is constant and small enough. Then, from every initialization,

$$\lim_{t \to \infty} \frac{w_t}{\lVert w_t \rVert_2} = \frac{\hat{w}}{\lVert \hat{w} \rVert_2} ,$$

where $\hat{w}$ is the [[maximum-margin classifier]] in the Euclidean norm. This is the direction that gradient descent reaches. For almost every data set, the difference between $w_t$ and $\log(t) \, \hat{w}$ also stays bounded.

> [!notation]
> - $\hat{w}$ — the maximum-margin classifier of the data in the Euclidean norm.
> - $\xi$ — the constant in the denominator of Adam. Here it is added inside the square root.
> - $\beta_1$, $\beta_2$ — the decay rates of the averages of the gradient and of its square.

```quote
Let Assumption 1, 2, and 3. (D) hold. Let $1>\beta_{2}>\beta_{1}^{4}\geq 0$, and the learning rate $\eta$ is a small enough constant (The upper bound of learning rate is complex, and we defer it to Appendix C.1). Then, with arbitrary initialization point $\bm{w}(1)$, deterministic Adam (Eq. 3) satisfies that $\bm{w}(t)-\ln(t)\hat{\bm{w}}$ is bounded as $t\rightarrow\infty$, and $\lim_{t\rightarrow\infty}\frac{\bm{w}(t)}{\|\bm{w}(t)\|}=\frac{\hat{\bm{w}}}{\|\hat{\bm{w}}\|}$.
```

## Proof

In the source, Appendix C, along the lines of its proof for gradient descent with momentum. A potential function, the loss plus a weighted squared length of the last step, never increases, so the squared gradients have a finite sum. The gradients then tend to zero, the constant $\xi$ sets the denominator of every coordinate alike, and the distance between $w_t$ and $\log(t) \, \hat{w}$ stays bounded.

## Remarks

- **The constant matters.** The bound on the step size is proportional to $\sqrt{\xi}$, so the theorem says nothing about Adam without the constant. For that version the limit is described by another norm: [[A converging run of Adam without a stability constant points to a KKT point of the infinity-norm margin problem]].
- **An experiment that seems to disagree.** [[Adam on separable data does not converge to the maximum-margin direction]] reports a run that ends in another direction. The source repeated that experiment (Remark 7 and Appendix F.1.2). At the learning rate 0.1 the angle between Adam's direction and the maximum-margin direction was still falling, and the angle of gradient descent had stopped above zero. At the learning rate 0.001 both angles kept falling.
- The theorem is about the limit of infinite time. It does not say how long the constant stays without effect.
