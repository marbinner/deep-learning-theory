---
type: assumption
summary: The width of the single hidden layer of a two-layer network is at least a fixed power of the input dimension, the power the statement using the condition names.
axis: regime
source: "[[deng2020understanding]]"
locator: "Theorem 3.1"
review: draft
---

The width $m$ of the one hidden layer of a two-layer network is finite and at least a fixed power of the input dimension $d$, the power that the statement under this condition names; every narrower network is outside the condition.

> [!notation]
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.

```quote
Suppose $m=\Omega(d^{5/2})$, there exists $\varepsilon_{\max}(m)=\Theta\big((\log m)^{-2}\big)$ and $\eta_{\max}(m,\varepsilon)=\min\{\Theta\big((\log m)^{-2}\big),\varepsilon^{2}\}$, if $\varepsilon<\varepsilon_{\max}(m)$, for any $\eta<\eta_{\max}(m,\varepsilon)$, with high probability, in $O(\eta^{-2})$ iterations, projected gradient descent will output a point ${\bm{\delta}}_{t}$ on the sphere which is $O(\eta^{1/2})$ close to some local minimum ${\bm{\delta}}^{*}$.
```

## Remarks

- The condition is on the width alone and says nothing about the number of training examples beyond that power; the source's Remark 2 contrasts it with the neural tangent kernel analyses, which ask for a width polynomial in the sample size.
- [[Polynomially wide network]] and [[Width above a threshold]] state the same kind of bound with the threshold left to the statement; this one fixes the threshold to a power of the input dimension, which is what the source's proof needs.
- At such a width the concentration the proof rests on holds: the norm of the gradient of the network on the ball and the angles between the gradients at two points of it are close to their expected values with high probability (Appendix A.1 of the source, Lemmas A.1 and A.2). Section 5.1.1 of the source reads these as holding at the scale of $\varepsilon$: the weights are independent of the input at initialization, so a smaller input scale at a fixed perturbation ratio gives a smaller $\varepsilon$ and the concentration holds with higher probability; the width alone does not settle it.