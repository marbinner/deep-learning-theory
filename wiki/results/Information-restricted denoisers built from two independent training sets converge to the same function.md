---
type: result
summary: When the log of the sample size exceeds the information in the restricted observation, the closed-form denoisers of two independent training sets both converge to the posterior mean under the data distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[hunt2026exact]]"
locator: "Proposition 4.1 and Appendix D.6, Theorem D.4"
assumes: ["[[Bayesian information-restricted denoiser]]", "[[Concentrated surprisal of a restricted observation of the noised image]]", "[[Independent samples from a distribution]]", "[[Sample size tending to infinity]]", "[[Gaussian noising of a data distribution]]"]
uses: ["[[Mutual information]]"]
independent-of: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Generalization of a generative model]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Build two [[Bayesian information-restricted denoiser|information-restricted denoisers]] from two independent training sets of $n$ images each, with the same restricted observation $\zeta_j$ of pixel $j$. Let the clean pixel values have finite variance, let the [[Concentrated surprisal of a restricted observation of the noised image|surprisal concentrate]], and let $\log n > \mathrm{I}(x; \zeta_j)$, by a margin proportional to $\log n$. As $n \to \infty$ both denoisers converge in probability to the same function, the posterior mean of the clean pixel given the observation,

$$\hat D_j(\zeta_j) \to \mathbb{E}[x_j \mid \zeta_j],$$

where the expectation is under the data distribution and not under a training set.

```quote
If $\ln|\mathcal{D}|>I(\varphi;\mathcal{C}_{x,t})$, the surprisal concentrates, and the pixel values have finite variance, then $M^{\mathcal{D}}_{x,t}[\mathcal{C}_{x,t}]$ and $M^{\mathcal{D}^{\prime}}_{x,t}[\mathcal{C}_{x,t}]$ both converge to the dataset-independent denoiser $\mathbb{E}_{P_{test}}[\varphi_{x}|\mathcal{C}_{x,t}]$, with an error that vanishes as $|\mathcal{D}|\to\infty$.
```

## Proof

The source writes the denoiser as a ratio of two averages over the training set. It bounds the probability that any training image has an extremely large likelihood ratio, by a Chernoff bound and a union bound. With the ratios cut off at that level, Chebyshev's inequality controls the numerator and the denominator. The bound on the probability of a large error goes to zero when $\log n$ exceeds a Rényi version of the surprisal of the observation, which tends to the divergence of the posterior from the prior as its order tends to one. Concentration then replaces that divergence by its mean, the mutual information (Appendix D.6).

## Remarks

- **What is learned.** Nothing is trained: the two denoisers are computed from two fixed training sets. The time is that of the diffusion, through the noise level.
- The limit is the best estimate from the restricted observation. It is not the best estimate from the whole noised image, so the denoiser can agree between training sets and still be biased. The source says that recovery of the data distribution is a separate question (Section 2.1).
- This is the closed-form counterpart of the agreement measured on trained networks in [[Denoisers trained on disjoint subsets learn the same model at a large sample size]].
- The margin is explicit in the source's proof (Eq. 134) and not in the theorem.
