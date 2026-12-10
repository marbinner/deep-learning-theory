---
type: result
summary: A wide multilayer perceptron in the maximal update parametrization learns features in the infinite-width limit, its last hidden layer changing by an amount that does not vanish with the width.
rigor: proved
kind: corollary
provenance: published
source: "[[yang2021feature]]"
locator: "Section 5.1"
assumes: ["[[Maximal update parametrization (definition)]]", "[[Activation that is tanh or a smooth ReLU]]", "[[Wide hidden layers]]", "[[Stochastic gradient descent (definition)]]", "[[Loss continuously differentiable in the prediction]]"]
independent-of: ["data", "target"]
shows: ["[[Feature learning in an infinite-width limit (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A multilayer perceptron in the [[Maximal update parametrization (definition)|maximal update parametrization]], with an [[Activation that is tanh or a smooth ReLU|activation that is tanh or a smooth ReLU]], trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with one example per step on a [[Loss continuously differentiable in the prediction|loss continuously differentiable in the prediction]], at a number of steps that does not grow with the width, [[Feature learning in an infinite-width limit (definition)|admits feature learning]] in the limit in which the [[Wide hidden layers|hidden widths grow without bound]]: the activation of the last hidden layer changes by an amount whose coordinates are of order one.

```quote
For general MLPs, we can also check $a_{L+1}=1/2,c=0$ on top of Eq. SP implies $r=0$ and thus admits feature learning by Theorem 3.6.
```

## Proof

In the source, by Theorem 3.6 and the exponents of the parametrization: Proposition 5.3 gives the exponent of the update of each layer, and it is zero for every layer in the maximal update parametrization, so the minimum over the layers, which is the feature learning exponent, is zero (Section 5.1, Section 5.3). The passage quoted is the check for the scaling of the output layer; the first-layer scaling of Section 5.2 leaves the exponent at zero.

## Remarks

- The statement is the reason the parametrization is called maximal: it is the stable parametrization in which every layer, and not only the last, changes the features by an amount that does not vanish with the width ([[In the maximal update parametrization every layer is updated maximally]]).
- The paper writes `a_{L+1}`, `c`, `r` and `n`; this note writes $\alpha_L$, $\gamma$ and $m$ as the [[abc-parametrization (definition)|definition of the family]] does.
- The result is about the limit; a network of finite width in the same parametrization learns features too, but the statement says nothing about how much.
