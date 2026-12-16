---
type: definition
kind: procedure
summary: A reward model whose reward is a linear combination of learned features with per-user coefficients, so that adapting to a new user is fitting a few coefficients on that user's judgments.
axis: architecture
source: "[[barreto2025capturing]]"
locator: "Section 4"
review: draft
---

A **reward-feature model** is a reward model in which the reward of a user $h$ over a context $x$ and a response $y$ is a linear combination of learned features,

$$r_h(x,y) = \langle \psi(x,y), u_h \rangle,$$

where $\psi$ is a feature function of the context and the response, shared by all users and learned from the rater-labeled data with each rater's own coefficients appearing in the likelihood, and $u_h$ is the coefficient vector of the user $h$, learned per user. The features are frozen when the model adapts to a new user: fitting $u_h$ on that user's few judgments is then logistic regression, a convex problem. Training maximizes the likelihood in which each rater's coefficients appear, and the source reads each feature as a criterion that humans use to express their preferences and each coefficient as how much that rater values the criterion.

> [!notation]
> - $h$ — a user of the population: the judge whose preference a label records.
> - $r_h$ — the reward function of the user $h$ in the reward-feature model: the inner product of the features with the user's coefficient vector.
> - $\psi$ — the feature function of the reward-feature model: a function of the context and the response, shared by all users, whose value is a vector. The source writes it in bold upright as `\boldsymbol{\mathrm{\phi}}`; the wiki writes the activation $\varphi$.
> - $u_h$ — the coefficient vector of the user $h$ in the reward-feature model: the vector whose inner product with the features gives the reward of that user. The source writes it in bold upright as `\boldsymbol{\mathrm{w}}_{h}`; the wiki reserves $w$ for a weight vector.

```quote
We define reward features as a function $\boldsymbol{\mathrm{\phi}}(x,y):\mathcal{X}\times\mathcal{Y}\rightarrow\mathbb{R}^{d}$. We then assume that the reward for individual $h$ is given by $$r_{h}(x,y)=\langle\boldsymbol{\mathrm{\phi}}(x,y),\boldsymbol{\mathrm{w}}_{h}\rangle,$$ where $\boldsymbol{\mathrm{w}}_{h}\in\mathbb{R}^{d}$ and $\langle\cdot,\cdot\rangle$ denotes inner product. [...] We call this architecture a reward-feature model (RFM). [...] since $\boldsymbol{\mathrm{\theta}}$ is frozen, optimising $\boldsymbol{\mathrm{w}}$ comes down to logistic regression, which is a well understood convex optimization problem
```

## Remarks

- The source calls the architecture RFM; this note avoids the abbreviation because the wiki already uses it for [[Recursive feature machine]].
- The source writes the feature function and the coefficient vectors in bold, `\boldsymbol{\mathrm{\phi}}` and `\boldsymbol{\mathrm{w}}_{h}`; this note writes them $\psi$ and $u_h$, because the wiki reserves $\varphi$ for the activation and $w$ for a weight vector.
- The reward of a user is linear in their own coefficients but arbitrarily non-linear in the inputs through $\psi$: the source notes that $\psi$ itself can be any complex function of the inputs, which is what lets a neural network learn the features.
- The architecture is one instance of an adaptive reward model, a reward model with parameters shared among all users and parameters specific to each user; the source argues for the linear-in-coefficients form because it makes adaptation convex and the coefficients interpretable, and because the adapted coefficients can be handed to a multi-objective policy method (Section 4).
- Concurrent works propose the same architecture with different names and emphases: Shenfeld et al. focus on the optimisation of training and adaptation and Bose et al. on an empirical evaluation (Section 6 of the source).