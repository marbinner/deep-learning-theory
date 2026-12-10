---
type: result
summary: In the maximal update parametrization every weight matrix of a wide multilayer perceptron changes what it contributes to the activations by an amount of order one, and this property singles out the parametrization among stable ones.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2021feature]]"
locator: "Theorem 5.6"
assumes: ["[[abc-parametrization (definition)]]", "[[Maximal update parametrization (definition)]]", "[[Stable abc-parametrization]]", "[[Activation that is tanh or a smooth ReLU]]", "[[Wide hidden layers]]", "[[Stochastic gradient descent (definition)]]", "[[Loss continuously differentiable in the prediction]]"]
independent-of: ["data", "target"]
about: ["[[Maximal update parametrization]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let a multilayer perceptron be parametrized by the [[Maximal update parametrization (definition)|maximal update parametrization]], with an [[Activation that is tanh or a smooth ReLU|activation that is tanh or a smooth ReLU]], trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] in the limit in which the [[Wide hidden layers|hidden widths grow without bound]]. Then every weight matrix $W^{(l)}$ of a hidden layer is **updated maximally**: the change in what it contributes to the activations of layer $l$, $(W^{(l)}_t - W^{(l)}_0) z^{(l-1)}_t(x)$, has coordinates of order one for some training routine, some time $t \ge 1$ and some input $x$. The output layer is also **updated maximally**, $(W^{(L)}_t - W^{(L)}_0) z^{(L-1)}_t(x)$ of order one, and **initialized maximally**, $W^{(L)}_0 (z^{(L-1)}_t(x) - z^{(L-1)}_0(x))$ of order one. Among [[Stable abc-parametrization|stable]] [[abc-parametrization (definition)|abc-parametrizations]], the maximal update parametrization is the only one with this property.

```quote
Theorem 5.6 . In $\mu$P, $W^{l}$ is updated maximally for every $l\in[L+1]$, and $W^{L+1}$ is also initialized maximally. $\mu$P is the unique stable abc-parametrization with this property.
```


## Proof

The source proves it from Proposition 5.3, which gives the exponent of the update of each layer, Proposition 5.5, which gives the two exponents of the output layer, and Theorem 3.3, which characterizes stable parametrizations (Section 5.3).

## Remarks

- "Updated maximally" is defined in Definition 5.2 of the source: it is the largest update that does not make the activations blow up with the width, in the sense that the exponent of the update is zero.
- The paper writes `W^l` for the weight matrix and `x^l` for the activation; this note writes $W^{(l)}$ and $z^{(l)}$ as the notation of the whole wiki does, and counts $L$ layers including the output layer.
- The output layer needs both properties: if it is initialized too small or updated too little, the logit stays at its initial value and the feature learning of the hidden layers has no effect (Section 5.3).
- The theorem is about the scaling of the parametrization, not about a particular run: it says that the updates have the stated size for some training routine, not for every one.
