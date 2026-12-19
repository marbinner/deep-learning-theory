---
type: result
summary: "In deep Gaussian VAEs on MNIST and CelebA, a large initial observation variance gives a variational distribution close to the prior in the MNIST experiments, and collapsed dimensions are sensitive to initialization even when learned."
rigor: empirical
provenance: published
source: "[[lucas2019dont]]"
locator: "Section 6.2, Table 1, Figures 5–6 and Appendix E, Figures 10–11"
assumes: ["[[Image density estimation on MNIST and CelebA]]", "[[Deep Gaussian variational autoencoder]]", "[[Large initial observation variance]]", "[[Evidence lower bound]]", "[[Adam]]"]
unreported: [target, regime]
shows: ["[[Posterior collapse]]"]
architectures: ["[[Variational autoencoders]]"]
about: ["[[Posterior collapse]]", "[[Latent variables ignored by a decoder]]"]
review: draft
---

In [[Deep Gaussian variational autoencoder|deep Gaussian variational autoencoders]] trained on [[Image density estimation on MNIST and CelebA|MNIST and CelebA images]] by maximizing the [[Evidence lower bound|evidence lower bound]] with [[Adam]], a large initial value of the Gaussian observation variance gives a variational distribution close to the prior in the source's MNIST experiments, and the number of collapsed latent dimensions is sensitive to the initialization even when the observation variance is learned in the source's MNIST and CelebA experiments. The source varies fixed values of the observation variance and learns it from different initializations; it calls a latent dimension $(\varepsilon, \delta)$-collapsed when $\mathbb{P}_{x \sim p}\bigl[\operatorname{KL}\bigl(q_\psi(z_i \mid x) \Vert P_\theta(z_i)\bigr) < \varepsilon\bigr] \ge 1 - \delta$, and fixes $\delta = 0.01$.

```quote
We observed that for large choices of $\sigma^{2}$ initialization the variational distribution matches the prior closely. This was true even when $\sigma^{2}$ is learned — suggesting that local optima may contribute to posterior collapse in deep VAEs.
[...]
We trained deep convolutional VAEs with 500 hidden dimensions on images from the CelebA dataset (resized to 64x64). We trained the CelebA VAEs with different fixed values of $\sigma^{2}$ and compared the ELBO before and after tuning $\sigma^{2}$ to the learned representations (Table 1). Further, we explored training the CelebA VAE while learning $\sigma^{2}$ over varied initializations of the observation noise. The VAE is sensitive to the initialization of the observation noise even when $\sigma^{2}$ is learned (in particular, in terms of the number of collapsed dimensions).
```

> [!notation]
> - $q_\psi$ — the approximate posterior of the latent given the observation, from the recognition model of the encoder; the same as in [[Evidence lower bound]].
> - $\psi$ — the variational parameters of the approximate posterior.
> - $z$ — the local latent variable; $z_i$ is its $i$-th coordinate, the part the $i$-th latent dimension carries.
> - $P_\theta$ — the generative model of the observation and the latent, with parameters $\theta$: the prior $P_\theta(z_i)$ on the latent and the conditional density of the observation.
> - $\varepsilon$ — the threshold on the Kullback–Leibler divergence below which a latent dimension is counted as collapsed.
> - $\delta$ — the tolerated fraction of inputs for which the divergence exceeds the threshold; the source fixes it at $0.01$.

## Method

The source trains two families of deep Gaussian VAEs on real-valued MNIST and CelebA: MNIST networks with 2 hidden layers in both encoder and decoder, ReLU activations and 200 latent dimensions, and CelebA convolutional networks with 500 hidden dimensions (Section 6.2). It varies the observation variance $\sigma^2$ over fixed values and also learns it from different initial values; each configuration is averaged over five trials (Section 6.2, Table 1 and Appendix E). It measures collapse as the percentage of latent dimensions whose Kullback–Leibler divergence from the prior is below $\varepsilon$ on at least $1 - \delta$ of the encoder inputs, with $\delta = 0.01$, and reports the percentage against $\varepsilon$ in Figures 5 and 6 for MNIST and Figures 10 and 11 in Appendix E for CelebA, and collapse percentages at a fixed threshold in Table 1.

## Remarks

- The source describes the result as evidence that local optima may contribute to posterior collapse in deep VAEs, and reports this sensitivity in both MNIST and CelebA experiments; it does not prove a theorem about deep nonlinear VAEs ([lucas2019dont], Section 6.2).
- The source's observation variance is `sigma^2`; the model is the Gaussian observation model of the deep Gaussian VAE ([Deep Gaussian variational autoencoder]).
- The source also reports that with fixed observation variance, KL annealing gives temporary relief from collapse but the model eventually returns to a collapsed solution (Appendix E.1, Figure 7).
- On [[Latent variables ignored by a decoder]]: in deep Gaussian VAEs, a large initial value of the Gaussian observation variance leaves the approximate posterior $q_\psi$ close to the prior $P_\theta$ in the source's MNIST experiments, and the number of collapsed dimensions is sensitive to that initialization even when the variance is learned in the source's MNIST and CelebA experiments, which the source reads as evidence that local optima may contribute to posterior collapse in deep VAEs.
