---
type: result
summary: For any pre-specified code, there is a prior on models such that the divergence of a point mass at a model from it is at most the model's code length in bits, minus the logarithm of a weight that the code length is given.
rigor: proved
kind: theorem
provenance: published
source: "[[zhou2019imagenet]]"
locator: "Theorem 4.1, with the proof in Section 4"
about: ["[[Compression bounds]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Kullback-Leibler divergence]]"]
review: draft
---

Let $c$ be a coding of the models in a discrete class, let $\mathrm{bits}_c(h)$ be the number of bits that $c$ needs to represent a model $h$, and let $\omega$ be a probability mass function on the positive integers. Let $\rho$ be the point mass at a compressed model $\hat h$. Then there is a prior $\mathcal{P}$ on the models such that

$$\operatorname{KL}(\rho, \mathcal{P}) \le \mathrm{bits}_c(\hat h) \log 2 - \log \omega\bigl(\mathrm{bits}_c(\hat h)\bigr),$$

where the divergence is the [[Kullback-Leibler divergence]]. The theorem holds for any code and any $\omega$; it uses no data and no training procedure.

```quote
Let $\lvert h\rvert_{c}$ denote the number of bits required to represent hypothesis $h$ using some pre-specified coding $c$. Let $\rho$ denote the point mass at the compressed model $\hat{h}$. Let $m$ denote any probability measure on the positive integers. There exists a prior $\pi_{c}$ such that:
```

> [!notation]
> - $\rho$ — the point mass at the compressed model: the posterior that puts all of its probability on $\hat h$.
> - $\mathcal{P}$ — the prior on models that the code induces.
> - $h$ — a model of the class that the code represents.
> - $\hat h$ — the compressed model: the model whose code length is read into the bound.
> - $c$ — the pre-specified coding of the models.
> - $\mathrm{bits}_c(h)$ — the number of bits of a pre-specified code that represents the model $h$: its compressed description length, counted in bits.
> - $\omega$ — a probability mass function on the positive integers, which weights each code length.
> - $Z$ — the normalizing constant of the prior.

## Proof

The source proves it in Section 4. The prior is

$$\mathcal{P}(h) = \frac{1}{Z}\, \omega\bigl(\mathrm{bits}_c(h)\bigr)\, 2^{-\mathrm{bits}_c(h)}, \qquad Z = \sum_{h} \omega\bigl(\mathrm{bits}_c(h)\bigr)\, 2^{-\mathrm{bits}_c(h)},$$

on the models that the code represents, and $Z \le 1$ because the code is injective and the sets of models of each length are disjoint. The divergence of a point mass at $\hat h$ from $\mathcal{P}$ is then $-\log \mathcal{P}(\hat h) = \mathrm{bits}_c(\hat h)\log 2 - \log \omega(\mathrm{bits}_c(\hat h)) + \log Z$, and $\log Z \le 0$ gives the bound.

## Remarks

- The result bounds the divergence, not the risk: it becomes a generalization bound when it is put into a PAC-Bayes bound, as in [[A compressed model has a non-vacuous test error bound on ImageNet]].
- The source writes the probability mass function on the positive integers as `m` and the prior as `\pi_c`; here they are $\omega$ and $\mathcal{P}$, because the sample size is $n$, the width is $m$ and $\pi$ is a constant in this wiki's notation.
- The bound is the "simple Occam bound" of the source: the complexity of a model is its code length, and the prior is chosen so that short codes have more mass. The source notes that the same inequality can be obtained as a weighted union bound, and that a variation of it is reported by McAllester.
- The theorem is stated for a point mass at one compressed model. A stochastic model obtained by adding noise to its weights has a larger divergence in general, which the source bounds separately (Theorem 4.3) by adding the divergence between the noise distributions.
