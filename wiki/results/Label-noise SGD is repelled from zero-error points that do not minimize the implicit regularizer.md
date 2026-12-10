---
type: result
summary: In a smooth network trained by label-noise SGD on the squared loss, a zero-error point is left when the implicit regularizer has a nonzero gradient along the zero-error manifold, and training stays near it when that gradient vanishes.
rigor: proved
kind: theorem
provenance: published
source: "[[blanc2020implicit]]"
locator: "Theorem 1"
assumes: ["[[Squared loss]]", "[[Label-noise stochastic gradient descent]]", "[[Small constant learning rate]]", "[[Smooth model output with Lipschitz derivatives]]", "[[Interpolation of the training data]]", "[[Initialization near a global minimizer]]"]
independent-of: ["data", "target", "regime"]
shows: ["[[Implicit bias]]"]
quantity: ["[[Implicit regularizer of label-noise SGD]]"]
models: []
architectures: []
review: draft
---

Let a model be trained by [[label-noise stochastic gradient descent]] on the [[squared loss]], with independent bounded label noise of unit variance added at every step, a [[small constant learning rate]], and a model whose output has [[smooth model output with Lipschitz derivatives]]. Let $\theta^\star$ be a parameter vector that fits the training data exactly ([[interpolation of the training data]]). If the [[implicit regularizer of label-noise SGD]] has zero gradient in every direction that leaves the model's outputs at the training inputs unchanged to first order, then $\theta^\star$ is **non-repellent**: for an initialization within a distance of order the square root of the learning rate, training stays within a distance of order the learning rate to the power $0.44$ of $\theta^\star$ for a time of order the learning rate to the power $-1.6$. If instead the regularizer has a nonzero gradient in the directions spanned by the zero-error manifold about $\theta^\star$, then $\theta^\star$ is **strongly repellent**: for an initialization within a distance of order the square root of the learning rate, by a time of order the learning rate to the power $-1.6$, training moves to a distance of order the learning rate to the power $0.4$ and lowers the regularizer by the same order. Each holds with probability tending to one as the learning rate goes to zero.

```quote
Consider the dynamics of the parameters, $\theta,$ of a deep network, trained via SGD to minimize $\ell_{2}$ loss, with independent bounded label noise of unit variance. Let parameters $\theta^{*}$ correspond to a model $f(\theta^{*},x)$ with zero training error, namely $f(\theta^{*},x_{i})=y_{i}$ for all $i=1,\ldots,n$. If the implicit regularizer has zero gradient in the span of directions where $f(\theta^{*},x_{i})$ has zero gradient, for all $i$, then $\theta^{*}$ is “non-repellent” in the sense of Definition 2 (meaning the dynamics will remain near $\theta^{*}$ with high probability for a sufficiently long time). Otherwise, if the implicit regularizer has non-zero gradient in the directions spanned by the zero error manifold about $\theta^{*}$, then $\theta^{*}$ is “strongly-repellent” in the sense of Definition 1 (implying that with high probability, the dynamics will lead away from $\theta^{*}$ and the value of the implicit regularizer will decrease significantly).
```

## Proof

In the source, Appendix A. A third-order expansion of the update around $\theta^\star$ turns the mean-zero label noise into an Ornstein–Uhlenbeck process, and the sign of the gradient of the implicit regularizer along the zero-error manifold decides whether the process is repelled from the point or stays near it. Definitions 1 and 2 quantify the two cases.

## Remarks

- The theorem is local: it characterizes the dynamics near a point with zero training error and over a time window of order the learning rate to the power $-1.6$. It does not prove that training reaches a minimizer of the implicit regularizer.
- The label noise has unit variance in the statement; the source's definitions fix that variance, and a different variance scales the strength of the effect.
- The result holds for networks of any width and depth and any smooth activation; it therefore names no one architecture. It assumes nothing about the data distribution or the true labels, which enter only through the requirement that $\theta^\star$ fits the training data.
- The description of the noise as an Ornstein–Uhlenbeck process is the intuition and the proof method; the theorem itself states only the movement and the decrease of the regularizer.