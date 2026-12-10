---
type: result
summary: A stable nontrivial abc-parametrization of an MLP reaches either a feature-learning infinite-width limit or a kernel limit, and never both.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2021feature]]"
locator: "Corollary 3.9"
assumes: ["[[Wide hidden layers]]", "[[Stable abc-parametrization]]", "[[Tanh or smooth-relu nonlinearity]]"]
independent-of: [data, target]
shows: ["[[Feature learning (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider an $L$-hidden-layer [[Multilayer perceptron]] of width $m$ in an abc-parametrization: each weight matrix is parametrized as $W^{(l)} = m^{-a^{(l)}} w^{(l)}$, each entry of the trainable parameter is initialized with variance $m^{-2\beta^{(l)}}$, and training runs with learning rate $\eta m^{-c}$. Assume the [[Stable abc-parametrization]] condition, assume the parametrization is nontrivial, in the sense of the source: the function it computes changes during training in the limit, and assume the nonlinearity is tanh or a smooth relu, the source's Assumption 3.1 ([[Tanh or smooth-relu nonlinearity]]). Then the infinite-width limit of the training dynamics is of exactly one of two kinds: it **admits feature learning**, in the sense of [[Feature learning (definition)|feature learning]], or it is in the **kernel regime**, in that the prediction evolves by kernel gradient descent in function space with some positive semidefinite kernel; never both. Feature learning holds exactly when the [[Stability exponent]] $r = 0$, and the kernel regime exactly when $r > 0$.

> [!notation]
> - $a^{(l)}$ — the power of $m$ by which the weight matrix of layer $l$ is divided in the parametrization.
> - $\beta^{(l)}$ — half the exponent of $m$ in the initialization variance of the trainable parameter of layer $l$: the source's $b_l$.
> - $c$ — the power of $m$ by which the learning rate is multiplied: the learning rate is $\eta m^{-c}$.
> - $r$ — the stability exponent of [[Stability exponent]].

```quote
A nontrivial stable abc-parametrization either admits feature learning or is in kernel regime, but not both. [...] Note that kernel regime (Definition 3.7) is not defined as lack of feature learning, so Corollary 3.9 is not a trivial statement.
```

## Proof

In the source, Section 3.2 and Appendix H: the two cases are $r = 0$ and $r > 0$ of the stability exponent, decided by Theorems 3.6 and 3.8, which follow from the Tensor Programs master theorem applied to the whole training computation.

## Remarks

- The source's Assumption 3.1 on the nonlinearity is needed: for a linear activation a one-hidden-layer linear network in which only the first layer is trained both admits feature learning and is in the kernel regime (the remark after Corollary 3.9 of the source).
- The kernel regime is defined by the evolution of the function, not as the absence of feature learning, so the dichotomy is not a tautology.
- The neural tangent parametrization is the kernel side ($r = 1/2$, kernel the neural tangent kernel) and the mean-field parametrization of one hidden layer the feature-learning side ($r = 0$); the maximal update parametrization is on the feature-learning side at every depth.
- The source proves this for stochastic gradient descent with batch size 1 on multilayer perceptrons in the main text; its Appendix C defines abc-parametrizations and $\mu$P for arbitrary architectures whose forward pass is a Tensor Program and states the optimality of $\mu$P there, but the dichotomy itself is proved for MLPs.
- This wiki writes $\beta^{(l)}$ for the initialization exponent where the source writes $b_l$, because $b^{(l)}$ is the bias vector of layer $l$ throughout the wiki.