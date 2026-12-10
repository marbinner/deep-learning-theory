---
type: definition
kind: quantity
summary: "How reliably a feature indicates the label of a training example: the probability that the sign of the feature equals the class."
source: "[[herrmann2024foundations]]"
locator: "Section 3"
review: draft
---

The **predictivity** of a feature is the probability that its sign indicates the class of the example: for a feature $z_i$ of a two-class problem with classes $y \in \{-1, +1\}$, the predictivity is $\rho_i = \mathbb{P}(y = \operatorname{sign}(z_i))$. It is the measure of how reliably the feature indicates the training-set labels, and it is the only property of a feature that a statistically optimal classifier is required to respect. [[herrmann2024foundations]] instantiate it in a generative framework where the two latent features $z = (z_{\mathrm{s}}, z_{\mathrm{c}})$, a possible shortcut and the core feature, are drawn from a class-conditional Gaussian with means $(y\mu_{\mathrm{s}}, y\mu_{\mathrm{c}})$ and correlation $\sigma_{\mathrm{sc}}$, so that the predictivity is set by the means through $\mu_i = \sqrt{2}\,\mathrm{erf}^{-1}(2\rho_i - 1)$, and the optimal decision boundary of each feature is $z_i = 0$.

```quote
Through symmetry, the optimal decision boundary for latent feature $i$ is $z_{i}=0$, allowing us to define the feature predictivity $\rho_{i}\equiv\Pr(y=\textrm{sign}(z_{i}))$.
```

> [!notation]
> - $z_i$ — the $i$-th latent feature of the generative framework of [[herrmann2024foundations]]; the subscript $\mathrm{s}$ names the feature that may be the shortcut and $\mathrm{c}$ the core feature.
> - $\mathrm{s}$ — the shortcut: the label of the latent feature that may be the shortcut.
> - $\mathrm{c}$ — the core: the label of the latent feature that determines the class.
> - $\rho_i$ — the predictivity of the feature $z_i$: the probability that its sign equals the class label.
> - $\mu_i$ — the mean of the feature $z_i$ in a class, a positive number; the predictivity $\rho_i$ is an increasing function of $\mu_i$.
> - $\sigma_{\mathrm{sc}}$ — the correlation between the two latent features $z_{\mathrm{s}}$ and $z_{\mathrm{c}}$.
> - $\operatorname{sign}$ — the sign function: $+1$ for a positive feature value, $-1$ for a negative one.
> - $\mathrm{erf}$ — the Gauss error function; the source sets the mean of a feature from its predictivity through $\mu_i = \sqrt{2}~\mathrm{erf}^{-1}(2\rho_i - 1)$, the inverse of the error function.

## Remarks

- Predictivity is a property of the feature and the label distribution, not of the model. A feature with predictivity one determines the label; a feature with predictivity one half carries no information.
- The framework makes predictivity the only thing a Bayes-optimal classifier must respect: when the two features are correlated, $\sigma_{\mathrm{sc}} > 0$, relying on both is Bayes optimal, and the source measures a model's reliance relative to that optimum (see [[Shortcut bias (definition)]]).
- The source contrasts predictivity with [[Availability of a feature (definition)]]: two features can have the same predictivity and differ in how easily a model extracts them from the input, and the models it studies then prefer the more available one.