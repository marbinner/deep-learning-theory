---
type: definition
kind: property
aliases: [Singular model, Nonidentifiable model]
summary: A statistical model that is either not one-to-one in its parameters or has a singular Fisher information matrix, so that the classical asymptotic theory of regular models does not apply.
source: "[[murfet2023deep]]"
locator: "Section 3"
review: draft
---

A statistical model is a family of conditional densities of the label given the input, indexed by a parameter $\theta \in \mathbb{R}^p$. It is **identifiable** when the map from the parameter to the density is one-to-one, and its **Fisher information matrix** at $\theta$ is the expectation, under the true distribution, of the outer product of the gradient of the log density with respect to the parameter. The model is **regular** when it is identifiable and its Fisher information matrix is positive definite at every parameter; it is **strictly singular** when it is not regular, so that either two parameters give the same density or the Fisher information matrix has a zero eigenvalue somewhere.

```quote
We say the model is identifiable if the mapping $w\mapsto p(y|x,w)$ is one-to-one. [...] A statistical model $p(y|x,w)$ is called regular if it is 1) identifiable and 2) has positive-definite Fisher information matrix. A statistical model is called strictly singular if it is not regular.
```

## Remarks

- The source writes the parameter as `w` and the parameter space as `W\subset\mathbb{R}^{d}`; here the parameter is $\theta$ and its dimension is $p$.
- A regular model is the case in which the classical theory applies: the truth is isolated in the parameter space and the divergence from it is quadratic, so the number of parameters is the number of parameters that matter. A strictly singular model is every other case, and the source reports that almost all statistical models and learning machines that extract hidden structures or hierarchical inferences are strictly singular ([[watanabe2022recent]], Section 1).
- The models the source gives as examples are those with hidden variables or a hierarchical structure: normal, Poisson and multinomial mixtures, latent Dirichlet allocation, matrix factorizations, Boltzmann machines, hidden and general Markov models, and neural networks ([[watanabe2022recent]], Section 1).
- Which networks are strictly singular is [[Rectified neural networks are strictly singular]].
