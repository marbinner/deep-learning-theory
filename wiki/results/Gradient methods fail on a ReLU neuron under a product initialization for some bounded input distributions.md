---
type: result
summary: "For any product initialization and the ReLU activation, there is a distribution supported on the unit ball and a unit target on which gradient flow, gradient descent and stochastic gradient descent keep a loss gap of order one over d."
rigor: proved
kind: theorem
provenance: published
source: "[[yehudai2020learning]]"
locator: "Theorem 3.1"
assumes: ["[[Bias-free single neuron]]", "[[Rectified linear activation of a single neuron]]", "[[Labels from a single-neuron teacher]]", "[[Data distribution with bounded support]]", "[[Population gradient method]]", "[[Product initialization]]", "[[Squared loss]]"]
independent-of: [regime]
about: ["[[Learning a single neuron]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

Let the model be a bias-free ReLU neuron and let the target labels be generated with no noise by a bias-free ReLU neuron with unit weight vector $v$, $\lVert v \rVert = 1$ ([[Rectified linear activation of a single neuron]], [[Labels from a single-neuron teacher]]), with the [[Squared loss]] as objective. Assume the initial weight $w_0$ is drawn from a product distribution ([[Product initialization]]).

There exists an input distribution supported in the unit ball ([[Data distribution with bounded support]]) and a unit target vector $v$ such that, with probability at least $1 - \exp(-d/4)$ over the draw of $w_0$, every one of gradient flow, gradient descent and stochastic gradient descent on the population squared risk ([[Population gradient method]]) satisfies, for every positive time or step,

$$F(w_t) - \inf_w F(w) \ge \frac{1}{8d},$$

where the left side is read with $w(t)$ for gradient flow and with the iterate $w_t$ for gradient descent and stochastic gradient descent.

```quote
Suppose that $\sigma$ is the ReLU function (with the convention that $\sigma^{\prime}(z)=\mathbbm{1}(z>0)$), and assume that $\mathbf{w}$ is sampled from a product distribution $D_{\mathbf{w}}$ (namely, each $w_{i}$ is sampled independently from some distribution ${D}_{\mathbf{w}}^{i}$). Then there exists a distribution $\mathcal{D}$ over the inputs, supported on $\{\mathbf{x}:\|\mathbf{x}\|\leq 1\}$, and $\mathbf{v}$ with $\|\mathbf{v}\|=1$ such that the following holds: With probability at least $1-\exp\left(-\frac{d}{4}\right)$ over the initialization point sampled from $D_{\mathbf{w}}$, if we run gradient flow, gradient descent or stochastic gradient descent, then for every $t>0$ we have $F(\mathbf{w}_{t})-\inf_{\mathbf{w}}F(\mathbf{w})\geq\frac{1}{8d}$ (for gradient flow $F(\mathbf{w}(t))-\inf_{\mathbf{w}}F(\mathbf{w})\geq\frac{1}{8d}$).
```

> [!notation]
> - $F$ — the population squared risk of the bias-free neuron.
> - $v$ — the unit weight vector of the target neuron.
> - $e_i$ — the $i$-th standard basis vector of $\mathbb{R}^d$.

## Proof

In the source, the proof of Theorem 3.1 is in Section 3.1. The distribution is uniform on the signed standard basis vectors $e_i$, where the sign of the $i$-th vector is chosen according to the probability that the $i$-th coordinate of the initialization is positive, and the target has coordinates of absolute value $1/\sqrt{d}$ with those signs. By Hoeffding's inequality at least $d/4$ coordinates of the initialization are inactive under the ReLU with probability at least $1 - \exp(-d/4)$; for each such coordinate the derivative of the population loss is zero, so the coordinate never changes under gradient flow, gradient descent or stochastic gradient descent, and the loss stays at least $1/(8d)$ above its minimum. The proof is not reproduced here.

## Remarks

- The source writes the activation as `σ`, the target as `\mathbf{v}`, and the parameter vector as `\mathbf{w}`; this note writes the bias-free neuron with $\varphi$, $v$ and $w$.
- The negative example is a finite distribution on the signed coordinate axes, supported on the unit sphere. The source notes that a mixture of smooth distributions concentrated around those support points gives the same conclusion without discreteness (Section 3.1).
- The theorem says that bounded support alone does not make gradient methods learn a ReLU neuron: the problem is the product initialization, which leaves coordinates inactive on a positive fraction of the sphere with constant probability. It does not contradict the positive results for Gaussian or marginals-spread inputs.
