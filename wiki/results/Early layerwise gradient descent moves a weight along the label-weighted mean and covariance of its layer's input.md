---
type: result
kind: theorem
summary: While every later layer is at a vanishing scale, the first gradient steps on a layer add a multiple of the label-weighted mean of its input, plus a multiple of its label-weighted covariance times the weight, plus a remainder.
rigor: proved
provenance: published
source: "[[dandi2026deep]]"
locator: "Theorem 2 of Appendix A, stated informally as Proposition 1"
assumes: ["[[Sequential gradient descent on the layers of a deep network with a fixed readout]]", "[[Each layer starts at a vanishing scale relative to the layer below it]]", "[[Smooth activation that vanishes at zero with three bounded derivatives]]", "[[Squared loss]]"]
independent-of: [data, target]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Feature learning in deep non-linear networks]]", "[[Hierarchical learning and backward feature correction]]"]
review: draft
---

Train a fully connected network with $L$ hidden layers on a fixed training set $\{(x_i, y_i)\}_{i=1}^n$ with the [[squared loss]], by [[Sequential gradient descent on the layers of a deep network with a fixed readout]] with learning rate $\eta$. Suppose that [[Each layer starts at a vanishing scale relative to the layer below it]], with scales $\alpha_1, \dots, \alpha_{L+1}$, and that the activation satisfies [[Smooth activation that vanishes at zero with three bounded derivatives]]. For layer $l$ let

$$\hat g^{(l)} = \frac{1}{n} \sum_{i=1}^{n} y_i\, z^{(l-1)}(x_i), \qquad \hat M^{(l)} = \frac{1}{n} \sum_{i=1}^{n} y_i\, z^{(l-1)}(x_i)\, z^{(l-1)}(x_i)^\top$$

be the label-weighted mean and covariance of its input. Then there are constants $\tau, C > 0$ such that, when each layer is trained for $T_l = \lfloor \tau \alpha_l / \eta \rfloor$ steps, the weights of layer $l$ stay of the order of $\alpha_l$, and for every unit $j$ that is not cut off from the output and every step $t < T_l$ of the training of its layer,

$$w^{(l)}_j(t+1) - w^{(l)}_j(t) = \eta\, \bar a^{(l)}_j \Bigl( \varphi'(0)\, \hat g^{(l)} + \varphi''(0)\, \hat M^{(l)} w^{(l)}_j(t) \Bigr) + \xi_j(t), \qquad \Bigl\lVert \sum_{t' < t} \xi_j(t') \Bigr\rVert \le C \alpha_l^3 .$$

Here $\bar a^{(l)}_j$ is the derivative of the output with respect to unit $j$ through the untrained layers, to leading order. It depends on the initialization only. A unit is not cut off from the output when $\lvert \bar a^{(l)}_j \rvert$ is at least a fixed positive fraction of $\alpha_{l+1} \cdots \alpha_{L+1}$, so that the paths from the unit to the output do not cancel.

> [!notation]
> - $\hat g^{(l)}$ — the label-weighted mean of the input of layer $l$ over the training set.
> - $\hat M^{(l)}$ — the label-weighted covariance of the input of layer $l$ over the training set, not centred.
> - $\bar a^{(l)}_j$ — the effective readout of unit $j$ of layer $l$: entry $j$ of $\varphi'(0)^{L-l}\, (W^{(L)}(0) \cdots W^{(l+1)}(0))^\top a$.
> - $\tau$ — the constant of the window: the number of steps times the learning rate is $\tau \alpha_l$.
> - $C$ — a constant that depends on the data, the widths, the depth and the activation, not on the scales.
> - $\xi_j(t)$ — the remainder of step $t$ for unit $j$.

```quote
for every layer $\ell$ , every neuron $i$ , and every $0\leq t\leq T_{\ell}$ , [...] Thus the layer receives an $O(\alpha_{\ell})$ update while staying on its initialization scale. [...] These initialization-dependent coefficients are independent across neurons $i$ .
```

## Proof

The source proves the theorem in Appendix A.1. The gradient of the weights of a unit is an average over the training set of the residual, times the derivative of the output with respect to the unit, times the derivative of the activation, times the input of the layer. The later layers are so small that the output is negligible, so the residual is the label up to a small error, and the derivative of the output with respect to the unit is the same for all inputs to leading order. In the window the weights stay of the order of $\alpha_l$, so the derivative of the activation can be expanded at zero to first order. Its constant term gives the mean, and its linear term the covariance times the weight.

## Remarks

- **What part of training is covered.** The window is short: the number of steps times the learning rate is $\tau \alpha_l$, which tends to zero with the scale. The theorem says nothing about the training of a layer after the window.
- **What does not follow.** The effective readout carries the scale of the readout and of the later layers, and is therefore small compared with $\alpha_l$. Over the window the first term then changes a weight by an amount that is small compared with $\alpha_l$, and the second by an amount that is small compared with $\alpha_l^3$, the bound on the remainder. This follows from the sizes in the statement; the source gives the larger upper bounds $\alpha_l$ and $\alpha_l^2$ for the two terms. So the bounds of the theorem do not show that the covariance term is larger than the remainder. The theorem gives the form of the first steps, and not an alignment of the weights with the eigenvectors of $\hat M^{(l)}$.
- **The step beyond the theorem.** The source continues the update past the window. Without the mean, the weight would grow as $\exp(\eta\, \bar a^{(l)}_j \varphi''(0)\, \hat M^{(l)} t)$ applied to its initial value, which favours the eigenvectors with large eigenvalues (Eq. (5)). [[Neural low-degree filtering]] is built on this picture, which the source calls a hypothesis about deep networks.
- An activation with $\varphi''(0) = 0$, such as the hyperbolic tangent, has no covariance term at this order. ReLU is not covered.
- The theorem holds for every fixed training set, so it says nothing about how many samples a feature needs.
- The source writes the label-weighted mean `û_ℓ`, the covariance `Ĉ^(ℓ)`, the activation `σ` and its derivatives at zero `c_0` and `c_1`.
