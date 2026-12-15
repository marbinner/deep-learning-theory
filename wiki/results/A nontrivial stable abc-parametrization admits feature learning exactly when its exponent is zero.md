---
type: result
summary: In an infinite-width multilayer perceptron, a parametrization that is stable and nontrivial learns features exactly when its feature learning exponent is zero.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2021feature]]"
locator: "Theorem 3.6"
assumes: ["[[abc-parametrization (definition)]]", "[[Stable abc-parametrization]]", "[[Nontrivial abc-parametrization]]", "[[Activation that is tanh or a smooth ReLU]]", "[[Wide hidden layers]]", "[[Stochastic gradient descent (definition)]]", "[[Loss continuously differentiable in the prediction]]"]
independent-of: ["data", "target"]
shows: ["[[Feature learning in an infinite-width limit (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a multilayer perceptron be parametrized by an [[abc-parametrization (definition)|abc-parametrization]] that is [[Stable abc-parametrization|stable]] and [[Nontrivial abc-parametrization|nontrivial]], with an [[Activation that is tanh or a smooth ReLU|activation that is tanh or a smooth ReLU]]. Let it be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with one example per step, on a [[Loss continuously differentiable in the prediction|loss continuously differentiable in the prediction]], at a number of steps that does not grow with the width, in the limit in which the [[Wide hidden layers|hidden widths grow without bound]]. Then the parametrization [[Feature learning in an infinite-width limit (definition)|admits feature learning]] if and only if its [[Feature learning exponent (definition)|feature learning exponent]] is zero.

```quote
Theorem 3.6 . A nontrivial stable abc-parametrization admits feature learning iff it evolves the feature kernel iff $r=0$.
```

## Proof

The source proves it in Appendix H as a consequence of Theorem H.13, the general classification theorem, and says so after Corollary 3.10. The main text gives the intuition beside Definition 3.2: the change of an activation after one step scales as $m^{-r}$, so $r=0$ is exactly the case in which it neither vanishes nor blows up with the width.

## Remarks

- The source states the theorem with a second equivalence, that the parametrization evolves the feature kernel; this note keeps the first and the last.
- The theorem does not say which features are learned or how fast; it says only that the last hidden layer changes by an amount that does not vanish with the width.
- The source notes that feature learning in a layer implies it in every layer above it (Theorem H.13).
- The source fixes the input dimension and takes the training time independent of the width, but it says nothing about the number of training examples in the limit ([[Wide hidden layers]]).
