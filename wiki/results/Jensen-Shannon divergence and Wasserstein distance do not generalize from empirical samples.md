---
type: result
summary: For an isotropic centred Gaussian in d dimensions, the Jensen-Shannon and Wasserstein distances from the distribution to its n-example empirical version stay at least log 2 and 1.1.
rigor: proved
kind: lemma
provenance: published
source: "[[arora2017generalization]]"
locator: "Lemma 1"
assumes: ["[[Gaussian distribution with variance one over the dimension]]", "[[Independent samples from a distribution]]"]
uses: ["[[Jensen-Shannon divergence (definition)]]", "[[Wasserstein distance]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Jensen-Shannon divergence (definition)]]", "[[Wasserstein distance]]"]
about: ["[[Generalization against a learned discriminator]]", "[[Generative adversarial networks]]"]
review: draft
---

Let $\mu = \mathcal{N}(0, I_d/d)$ be the isotropic centred Gaussian on $\mathbb{R}^d$ and let $\hat\mu_n$ be the empirical distribution of $n$ independent samples from $\mu$. Then the Jensen-Shannon divergence and the Wasserstein distance between the two satisfy

$$d_{\mathrm{JS}}(\mu,\hat\mu_n) = \log 2, \qquad d_W(\mu,\hat\mu_n) \ge 1.1 .$$

Consequently, if the generator distribution is $\mu$ itself, the population Wasserstein distance is $0$ while the empirical distance between independent empirical versions stays above $1$ for any polynomial sample; if the generator distribution is the empirical distribution $\hat\mu_n$ that memorizes the training sample, the empirical distance can be near zero while the population value is at least $\log 2$ or $1.1$.

> [!notation]
> - $\mu$ — the isotropic centred Gaussian $\mathcal{N}(0, I_d/d)$.
> - $\hat\mu_n$ — the empirical distribution of $n$ independent samples from $\mu$.

```quote
#### Lemma 1 .
Let $\mu$ be uniform Gaussian distributions $\mathcal{N}(0,\frac{1}{d}I)$ and $\hat{\mu}$ be an empirical versions of $\mu$ with $m$ examples. Then we have $d_{JS}(\mu,\hat{\mu})=\log 2$, $d_{W}(\mu,\hat{\mu})\geq 1.1$.
There are two consequences of Lemma 1. First, consider the situation where $\mathcal{D}_{real}=\mathcal{D}_{G}=\mu$. Then we have that $d_{W}(\mathcal{D}_{real},\mathcal{D}_{G})=0$ but $d_{W}(\hat{\mathcal{D}}_{real},\hat{\mathcal{D}}_{G})>1$ as long as we have polynomial number of examples. This violates the generalization definition equation (3).
```

## Proof

In the source, the claim follows from the concentration of a Gaussian empirical distribution in high dimension; the source proves it for Jensen-Shannon and Wasserstein distances in Appendix B.1 of [[arora2017generalization]].

## Remarks

- The source writes the sample size as `m` and the distribution as a "uniform Gaussian distribution" $\mathcal{N}(0, \frac{1}{d}I)$; this note writes $n$ and $\mu = \mathcal{N}(0, I_d/d)$.
- The second consequence of the lemma in the source is that a generator that memorizes the training sample can make the empirical Wasserstein distance close to zero while the population distance stays above one. The same argument applies to the Jensen-Shannon divergence.
