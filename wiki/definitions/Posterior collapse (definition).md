---
type: definition
kind: property
summary: "A latent variable's posterior collapses at a parameter value when the posterior given the observation equals the prior for every observation."
source: "[[wang2023posterior]]"
locator: "Definition 1"
review: draft
---

The posterior of a local latent variable $z$ in a probability model with joint density $P(x, z; \theta)$ **collapses** at a parameter value $\theta = \hat\theta$ when, for every observation $x$,

$$P(z \mid x; \hat\theta) = P(z),$$

so the posterior of the latent given the observation equals its prior.

```quote
#### Definition 1 (Posterior
collapse [ 6 , 8 , 62 , 38 ] ) .

Given a probability model $p(\mathbf{\boldsymbol{x}},\mathbf{\boldsymbol{z}}\,;\,\theta)$, a parameter value
$\theta=\hat{\theta}$, and a dataset $\mathbf{\boldsymbol{x}}=(x_{1},\ldots,x_{n})$, the posterior of the latent variables $\mathbf{\boldsymbol{z}}$ collapses
if

$\displaystyle p(\mathbf{\boldsymbol{z}}\,|\,\mathbf{\boldsymbol{x}}\,;\,\hat{\theta})=p(\mathbf{\boldsymbol{z}}).$
```

> [!notation]
> - $P$ — a density of the probability model: the joint density $P(x, z; \theta)$ of the observation $x$ and the local latent variable $z$, the prior $P(z)$ on the latent, the posterior $P(z \mid x; \theta)$ and the likelihood $P(x \mid z; \theta)$. The source writes `p`.
> - $z$ — the local latent variable; $z_i$ is its value for observation $i$.
> - $\hat\theta$ — the parameter value at which the posterior is compared with the prior.

## Remarks

- The source defines collapse for the local latent variables of a probability model, and notes that when the model is a variational autoencoder with one local latent per observation, the condition is equivalent to $P(z_i \mid x_i; \hat\theta) = P(z_i)$ for every $i$ ([[wang2023posterior]], Section 2.1).
- The definition is for the exact posterior at a given parameter value. The source notes that an overly restrictive variational family can also produce an approximate posterior equal to the prior when the exact posterior is not, which it distinguishes from collapse of the exact posterior ([[wang2023posterior]], Section 2).
- The source's phenomenon is also called latent variable collapse, KL vanishing and over-pruning ([[wang2023posterior]], Section 1); this wiki uses one name, posterior collapse.
