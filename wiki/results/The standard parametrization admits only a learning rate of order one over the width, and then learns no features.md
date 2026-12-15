---
type: result
summary: In the standard parametrization a wide multilayer perceptron admits only a learning rate of order one over the width if its logits are to stay bounded, and at that learning rate it learns no features.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2021feature]]"
locator: "Theorem 4.1"
assumes: ["[[abc-parametrization (definition)]]", "[[Activation that is tanh or a smooth ReLU]]", "[[Wide hidden layers]]", "[[Stochastic gradient descent (definition)]]", "[[Loss continuously differentiable in the prediction]]"]
independent-of: ["data", "target"]
excludes: ["[[Feature learning in an infinite-width limit (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a multilayer perceptron be in the standard parametrization of the [[abc-parametrization (definition)|abc-parametrizations]]: $\alpha_l = 0$ for every $l$, $\beta_1 = 0$ and $\beta_l = 1/2$ for $l \ge 2$, with an [[Activation that is tanh or a smooth ReLU|activation that is tanh or a smooth ReLU]]. Let the [[Wide hidden layers|hidden widths grow without bound]]. Then [[Stochastic gradient descent (definition)|stochastic gradient descent]] with one example per step can use only a learning rate of order $1/m$, that is $\gamma = 1$, if the expected squared logit is to stay bounded for every training routine, time and input, and at that learning rate the parametrization [[Feature learning in an infinite-width limit (definition)|learns no features]].

```quote
Theorem 4.1 . An $L$-hidden-layer MLP in standard parametrization (see Eq. SP and Table 1) can only allow SGD learning rate of order $O(1/n)$ if we require $\lim_{n\to\infty}\operatorname*{\mathbb{E}}f_{t}(\xi)^{2}<\infty$ for all training routine, time $t$, and input $\xi$. In this case, it is in kernel regime and does not admit feature learning.
```

## Proof

The source proves it from Theorem 3.3 and Corollary 3.9 (Section 4). The main text derives the learning rate by one step of stochastic gradient descent: with the logits of order one at initialization and a learning rate larger than order $1/m$, the logit changes by an amount that grows with the width after a single step.

## Remarks

- The paper also proves the corresponding statement for the neural tangent parametrization, whose learning rate must be of order one and whose limit is the kernel limit (Section 3.2, Table 1).
- The theorem is the reason the maximal update parametrization divides the logits by $\sqrt{m}$: with that division the learning rate can be of order one and the logit stays bounded (Section 5.1).
- The paper writes `n` for the width and `a_l`, `b_l`, `c` for the exponents; this note writes $m$, $\alpha_l$, $\beta_l$ and $\gamma$, and counts $L$ layers including the output layer.
- The statement does not say that a finite-width standard-parametrization network learns no features; the paper says the failure is in the infinite-width limit (Section 1).
- The paper states Theorem 4.1 without a condition on the activation, but its proof runs through the classification of Section 3: the paper says the general case "follows trivially from Theorems 3.3 and 3.9" (line 814, the paper's typo for Corollary 3.9), and both results are stated under Assumption 3.1, that the activation is tanh or a smooth ReLU. The theorem holds under that assumption, which this note lists; the paper's Remark H.15 says the dependence on tanh or `$\sigma$-gelu` is only needed to construct a training routine that leads to feature learning for `$r=0$`, and that the authors expect the result to hold for generic activations.
