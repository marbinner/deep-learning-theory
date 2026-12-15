---
type: result
summary: A wide multilayer perceptron in the maximal update parametrization learns features in the infinite-width limit, its last hidden layer changing by an amount that does not vanish with the width.
rigor: proved
kind: corollary
provenance: published
source: "[[yang2021feature]]"
locator: "Section 5, 5.1"
assumes: ["[[Maximal update parametrization (definition)]]", "[[Stable abc-parametrization]]", "[[Nontrivial abc-parametrization]]", "[[Activation that is tanh or a smooth ReLU]]", "[[Wide hidden layers]]", "[[Stochastic gradient descent (definition)]]", "[[Loss continuously differentiable in the prediction]]"]
independent-of: ["data", "target"]
shows: ["[[Feature learning in an infinite-width limit (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A multilayer perceptron in the [[Maximal update parametrization (definition)|maximal update parametrization]] — which is [[Stable abc-parametrization|stable]] and [[Nontrivial abc-parametrization|nontrivial]] — with an [[Activation that is tanh or a smooth ReLU|activation that is tanh or a smooth ReLU]], trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with one example per step on a [[Loss continuously differentiable in the prediction|loss continuously differentiable in the prediction]], at a number of steps that does not grow with the width, [[Feature learning in an infinite-width limit (definition)|admits feature learning]] in the limit in which the [[Wide hidden layers|hidden widths grow without bound]]: the activation of the last hidden layer changes by an amount whose coordinates are of order one.

```quote
1) To enable feature learning, it suffices to divide the logits by $\sqrt{n}$ and use $\Theta(1)$ learning rate, i.e. set $a_{L+1}=1/2,c=0$ on top of Eq. SP; 2) to allow every layer to perform feature learning, we should furthermore set $a_{1}=-1/2,b_{1}=1/2$.
```

## Proof

The quoted sentence is the source's own route: dividing the logits by $\sqrt{n}$ and using a learning rate of order one — `a_{L+1}=1/2`, `c=0` on top of the standard parametrization — makes the feature learning exponent $r$ of [[Feature learning exponent (definition)|Definition 3.2]] zero, and [[A nontrivial stable abc-parametrization admits feature learning exactly when its exponent is zero|Theorem 3.6]] then gives feature learning; the first-layer scaling `a_1=-1/2`, `b_1=1/2` of [[Maximal update parametrization (definition)|Definition 5.1]] extends this to every layer. The source shows the calculation in the two-hidden-layer linear MLP of Section 5.1, where only the middle layer is trained: after one step with learning rate of order one the logit changes by $\Theta(1)$ (Equation 15). The first-layer scaling is proposed in Section 5.2, and Definition 5.1 assembles the two into the maximal update parametrization.

## Remarks

- The statement is the reason the parametrization is called maximal: it is the stable parametrization in which every layer, and not only the last, changes the features by an amount that does not vanish with the width ([[In the maximal update parametrization every layer is updated maximally]]).
- The paper writes `a_{L+1}`, `c`, `r` and `n`; this note writes $\alpha_L$, $\gamma$ and $m$ as the [[abc-parametrization (definition)|definition of the family]] does.
- The result is about the limit; a network of finite width in the same parametrization learns features too, but the statement says nothing about how much.
