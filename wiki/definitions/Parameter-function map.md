---
type: definition
kind: object
summary: The map from a model's parameters to the function that the model computes with them, which fixes the prior over functions that random parameters induce.
axis: architecture
source: "[[mingard2021sgd]]"
locator: "Section 2, Definition 2.1"
review: draft
---

Consider a model with parameters $\theta \in \mathbb{R}^{p}$ whose functions map the input space $\mathcal{X}$ to the output space $\mathcal{Y}$, and let $\mathcal{F} \subseteq \mathcal{Y}^{\mathcal{X}}$ be the set of functions that the model can compute. The **parameter-function map** is

$$\mathcal{M} : \mathbb{R}^{p} \to \mathcal{F}, \qquad \theta \mapsto f(\cdot; \theta),$$

the map that sends a parameter vector to the function the model computes with it. Two parameter vectors that compute the same function on the inputs of interest are one point of $\mathcal{F}$ for the purpose of this map, so the map is many-to-one whenever the model is overparameterized.

```quote
Consider a parameterised supervised model, and let the input space be $\mathcal{X}$ and the output space be $\mathcal{Y}$. The space of functions the model can express is a set $\mathcal{F}\subseteq\mathcal{Y}^{\mathcal{X}}$. If the model has some number of parameters, taking values within a set $\Theta\subseteq\mathbb{R}^{p}$, then the parameter-function map $\mathcal{M}$ is defined by [...] where $f_{\theta}$ is the function corresponding to parameters $\theta\in\Theta$.
```

> [!notation]
> - $\mathcal{M}$ — the parameter-function map of a model.

## Remarks

- The source writes the parameter space as `Θ`; this note writes $\mathbb{R}^{p}$ because $\Theta$ is the neural tangent kernel in this wiki.
- The source takes $\mathcal{F}$ to be the set of outputs of the model on the inputs of a fixed dataset, so that two functions are the same when they agree on those inputs (Section 2, after Definition 2.1). This note keeps that reading: the map is defined on the inputs a statement is about.
- The map is a definition of a model and fixes the architecture: the prior that random parameters induce over functions, and so the Bayesian posterior, is a property of the map ([[Volume of a function in parameter space]]).
