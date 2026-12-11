---
type: result
summary: The local latent variables of a probability model are non-identifiable at a parameter value if and only if the posterior of the latent variables collapses, the posterior equal to the prior for every observation.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2023posterior]]"
locator: "Theorem 1"
assumes: []
independent-of: [data, target, initialization, objective, algorithm, regime]
shows: []
excludes: []
quantity: []
uses: []
models: []
architectures: ["[[Variational autoencoders]]"]
review: draft
---

Consider a probability model with a joint density $P(x, z; \theta)$ of an observation $x$ and a local latent variable $z$, a dataset $x$ and a parameter value $\theta = \hat\theta$. The local latent variables are [[Identifiability of a model|non-identifiable]] at $\hat\theta$ — the likelihood $P(x \mid z; \hat\theta)$ is the same function of $z$ for every value $z$ can take — if and only if the **posterior** of the latent variable **collapses**, the posterior equal to the prior for every observation,

$$P(z \mid x; \hat\theta) = P(z).$$

The result is an equivalence between two properties of the model at a given parameter value: non-identifiability of the latent variable on one side, collapse of its posterior on the other. It is stated for the exact posterior and abstracts away computation, so it says nothing about how the parameter $\hat\theta$ is found or whether an approximate posterior collapses when the exact one does not.

```quote
#### Theorem 1 (Latent variable non-identifiability $\Leftrightarrow$
Posterior collapse) .

Consider a probability model $p(\mathbf{\boldsymbol{x}},\mathbf{\boldsymbol{z}}\,;\,\theta)$, a dataset $\mathbf{\boldsymbol{x}}$, and a parameter value $\theta=\hat{\theta}$. The local latent variables $\mathbf{\boldsymbol{z}}$ are non-identifiable at $\hat{\theta}$ if and only if the posterior of the latent variable $\mathbf{\boldsymbol{z}}$ collapses, $p(\mathbf{\boldsymbol{z}}\,|\,\mathbf{\boldsymbol{x}})=p(\mathbf{\boldsymbol{z}})$.
```

> [!notation]
> - $P$ — a density of the model: the joint density $P(x, z; \theta)$ of the observation $x$ and the local latent variable $z$ under the parameter $\theta$, the prior $P(z)$ on the latent, the posterior $P(z \mid x; \theta)$ and the likelihood $P(x \mid z; \theta)$. The source writes `p`.
> - $z$ — the local latent variable; $z_i$ is its value for observation $i$.
> - $\hat\theta$ — the parameter value at which the latent variable and the posterior are compared.

## Proof

In the source, immediately after the statement. Both directions are Bayes' rule: if the likelihood is constant in $z$, then $P(z \mid x; \hat\theta) \propto P(z)\, P(x \mid z; \hat\theta) \propto P(z)$, so the posterior equals the prior; conversely, if the posterior equals the prior, then $P(x \mid z; \hat\theta)$ must be constant in $z$, or the posterior would differ from the prior as a function of $z$.

## Remarks

- The equivalence is at a given parameter value and for the exact posterior. The source notes that a restrictive variational family can collapse an approximate posterior that the exact one does not, so the theorem characterizes collapse of the model, not of a fitted approximation ([[wang2023posterior]], Section 2).
- The source's reading is that posterior collapse "mainly arises from the model and the data, rather than from inference or optimization": if the maximum-likelihood parameters make the latent non-identifiable, collapse follows, and iterates during fitting may pass between collapsed and non-collapsed parameter values (Section 2.1).
- Because the equivalence holds for any probability model with local latents, collapse is not specific to neural networks or variational inference: it can occur in classical models fitted with exact inference, such as Gaussian mixture models and probabilistic principal component analysis (Sections 1 and 4.2, Appendix A).
- The theorem says when the posterior collapses, not what to do about it: the [[Latent identifiable variational autoencoder (definition)|lidvae]] keeps the latent identifiable by making the likelihood injective, which by this theorem keeps the posterior from collapsing.
