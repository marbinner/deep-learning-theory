---
type: assumption
summary: The loss of one example is locally strongly concave in the input inside the perturbation ball, so the inner maximization has a well-conditioned maximum.
axis: objective
source: "[[wang2022convergence]]"
locator: "Assumption 2"
review: draft
---

Inside the perturbation ball $\mathcal{X} = \{ x : \lVert x - x_0 \rVert_\infty \le \varepsilon \}$ around a clean input $x_0$, the loss $f(\theta, x)$ of one example is $\mu$-strongly concave in the input: there is a constant $\mu > 0$ such that for all $x_1, x_2 \in \mathcal{X}$,

$$f(\theta, x_1) \le f(\theta, x_2) + \langle \nabla_x f(\theta, x_2),\, x_1 - x_2 \rangle - \frac{\mu}{2} \lVert x_1 - x_2 \rVert_2^2 .$$

```quote
Assumption 2. $f({\bm{\theta}},\mathbf{x})$ is locally $\mu$-strongly concave in $\mathcal{X}_{i}=\{\mathbf{x}:\|\mathbf{x}-\mathbf{x}_{i}^{0}\|_{\infty}\leq\epsilon\}$ for all $i\in[n]$, i.e., for any $\mathbf{x}_{1},\mathbf{x}_{2}\in\mathcal{X}_{i}$, it holds that

$f({\bm{\theta}},\mathbf{x}_{1})\leq f({\bm{\theta}},\mathbf{x}_{2})+\langle\nabla_{\mathbf{x}}f({\bm{\theta}},\mathbf{x}_{2}),\mathbf{x}_{1}-\mathbf{x}_{2}\rangle-\frac{\mu}{2}\|\mathbf{x}_{1}-\mathbf{x}_{2}\|_{2}^{2}$.
```

> [!notation]
> - $\mu$ — the strong concavity of the loss of one example in the input inside the perturbation ball: the constant with which the loss falls below its tangent plane.
> - $\varepsilon$ — the radius of the perturbation ball, as in [[Adversarial training]].
> - $x_0$ — the clean input of one example, the centre of its perturbation ball; the source writes it with a bold x and a superscript zero for each example.

## Remarks

- The condition is local and inside one ball: it says the inner maximization of [[Adversarial training]] has a maximum that the gradient identifies sharply, with a curvature bounded away from zero. It is the condition that makes the first-order stationarity criterion of [[wang2022convergence]] a measure of the quality of the inner solution.
- The source says the condition can be verified through the relation between robust and distributional robust optimization (Section 4.2), and does not check it on any network; its own experiments run on ReLU networks, for which the loss is piecewise linear in the input, so the condition is a hypothesis of the proof and not a measured property.
- It is stronger than concavity of the loss in the input: a linear loss in the input, which a linear classifier with a hinge-type loss has, meets concavity but not strong concavity, and the theorem does not cover it.