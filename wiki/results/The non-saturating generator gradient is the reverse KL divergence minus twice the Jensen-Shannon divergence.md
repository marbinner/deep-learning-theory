---
type: result
summary: With the discriminator fixed at its optimum, the gradient of the non-saturating generator objective is the gradient of the reversed Kullback–Leibler divergence minus twice the Jensen–Shannon divergence.
rigor: proved
kind: theorem
provenance: published
source: "[[arjovsky2017towards]]"
locator: "Theorem 2.5"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[The data and the generator have densities]]"]
uses: ["[[Jensen-Shannon divergence (definition)]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let a [[Generative adversarial network (definition)|generative adversarial network]] have a generator with distribution $\mathcal{G}$, let the data and the generator have [[The data and the generator have densities|densities]], and let the generator be trained by the [[Generative adversarial game (definition)|non-saturating objective]] $-\log D(g(z))$, with the discriminator fixed at the one that is optimal for the generator at the parameters $\theta_0$. Then the gradient of the objective at $\theta_0$ is

$$\mathbb{E}_{z}\left[-\nabla_\theta \log D^\star(g_\theta(z))\right] = \nabla_\theta\left[\operatorname{KL}(\mathcal{G} \Vert \mathcal{D}) - 2\operatorname{JS}(\mathcal{G} \Vert \mathcal{D})\right],$$

the right side evaluated at $\theta_0$.

```quote
Let $\mathbb{P}_{r}$ and $\mathbb{P}_{g_{\theta}}$ be two continuous distributions, with densities $P_{r}$ and $P_{g_{\theta}}$ respectively. [...]

$$\mathbb{E}_{z\sim p(z)}\left[-\nabla_{\theta}\log D^{*}(g_{\theta}(z))|_{\theta=\theta_{0}}\right]=\nabla_{\theta}\left[KL(\mathbb{P}_{g_{\theta}}\|\mathbb{P}_{r})-2JSD(\mathbb{P}_{g_{\theta}}\|\mathbb{P}_{r})\right]|_{\theta=\theta_{0}}$$
```

## Proof

In the source, Theorem 2.5. The gradient of $\log(1 - D^\star)$ at $\theta_0$ is the gradient of twice the Jensen–Shannon divergence, which is the result of [[The generative adversarial game has its only optimum where the generator reproduces the data]]; the gradient of the reversed Kullback–Leibler divergence is written by the source through the identity $\operatorname{KL}(\mathcal{G} \Vert \mathcal{D}) = -\mathbb{E}_z[\log(D^\star/(1 - D^\star))] - \operatorname{KL}(\mathcal{G} \Vert \mathcal{G}_0)$, where $\mathcal{G}_0$ is the generator's distribution at $\theta_0$, whose last term has zero gradient at $\theta_0$. Subtracting the two gives the identity.

## Remarks

- The source writes the identity with its `JSD`, which is the [[Jensen-Shannon divergence (definition)|divergence of this wiki]]: its Section 1 defines it as the average of the two Kullback–Leibler divergences to the average distribution, the same convention as Eq. (6) of [[goodfellow2014generative]].
- The source reads the identity as follows: the Kullback–Leibler divergence that appears is the reversed one, which assigns a high cost to generating samples that look fake and a low cost to leaving out parts of the data, and the Jensen–Shannon term enters with the opposite sign. It says that this explains what is observed in practice, that stabilized GANs generate good-looking samples, and that it justifies the common conjecture that GANs leave out an extensive amount of modes.
- The identity is about the gradient at the optimal discriminator. The next result says that a discriminator at or near that optimum gives a gradient of infinite variance for this same objective, so the identity is not a statement that the update is stable.
