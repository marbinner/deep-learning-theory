---
type: result
summary: Averaged over training sets, the optimal linear denoiser equals the one of the whole distribution at a noise variance that is larger by a self-consistent equation in n and the covariance, so it shrinks low-variance directions too much.
rigor: heuristic
provenance: published
source: "[[wang2026random]]"
locator: "Section 4.2, Result 4.1; Section 5.1, Result 5.1; Appendix C.2"
assumes: ["[[Optimal linear denoiser of a training set]]", "[[Random design with a general covariance]]", "[[Gaussian noising of a data distribution]]", "[[Proportional growth of the sample and the input dimension]]"]
uses: ["[[Deterministic equivalent of a resolvent]]"]
independent-of: [initialization]
architectures: ["[[Diffusion models]]"]
frameworks: ["[[Deterministic equivalents]]", "[[Random matrix theory]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Let $\hat D$ be the [[optimal linear denoiser of a training set]] of $n$ independent inputs with mean $\mu$ and covariance $\Sigma$, and take its mean as known. Let $\bar\sigma^2$ be the positive solution of

$$\bar\sigma^2 - \sigma^2 = \frac{\bar\sigma^2}{n} \operatorname{tr}\bigl[\Sigma (\Sigma + \bar\sigma^2 I)^{-1}\bigr] ,$$

which is larger than $\sigma^2$. Then, as $n$ and $d$ grow in proportion, for a fixed noised input $z$ and a fixed direction $v$,

$$\mathbb{E}\bigl[v^\top \hat D(z; \sigma)\bigr] \simeq v^\top \Bigl[\mu + \Sigma (\Sigma + \bar\sigma^2 I)^{-1} (z - \mu)\Bigr] .$$

The expectation is over training sets. The right side is the optimal linear denoiser of the whole distribution at the noise variance $\bar\sigma^2$ in place of $\sigma^2$. The change is largest at small noise and for $n$ much smaller than $d$, and it affects most the directions in which the data vary little.

```quote
where $\kappa$ is the unique positive solution to the self-consistent equation (Silverstein, 1995; Marchenko and Pastur, 1967).
$\displaystyle\kappa(\lambda)-\lambda$ $\displaystyle=\gamma\kappa(\lambda)\int_{0}^{\infty}\frac{sd\nu(s)}{\kappa(\lambda)+s}$
$\displaystyle=\gamma\kappa(\lambda)\operatorname{tr}[\bm{\Sigma}(\bm{\Sigma}+\kappa(\lambda)I)^{-1}],$
[...]
In expectation, finite data act by renormalizing the noise scale, $\sigma^{2}\to\kappa(\sigma^{2})$, in the population denoiser. This is equivalent to adding an adaptive Ridge penalty to the DSM objective. Compared to the population solution $\mathbf{D}_{\bm{\Sigma}}^{*}$, the finite-sample denoiser shrinks low-variance directions more aggressively, treating them as noise and pulling outputs toward the dataset mean
```

> [!notation]
> - $\bar\sigma^2$ — the renormalized noise variance: the noise variance at which the denoiser of the whole distribution equals the average denoiser of a finite training set. The source writes it `\kappa(\sigma^2)`.
> - $\mu$ — the mean of the data distribution.
> - $v$ — a fixed direction in which the output is measured.
> - $z$ — a noised input.

## Derivation

The denoiser depends on the training set through the matrix $\hat\Sigma (\hat\Sigma + \sigma^2 I)^{-1}$. The known deterministic equivalent of this matrix is $\Sigma (\Sigma + \bar\sigma^2 I)^{-1}$, with the self-consistent equation above (Section 4.1). For the map from noise to sample the source writes the square root of $\hat\Sigma$ as an integral of such matrices over noise variances and replaces each of them (Appendix C.4).

## Remarks

- **What is learned.** The denoiser is linear in the noised input, so only a readout is fitted and no features. The training set is fixed. The result is about the minimizer and has no training time.
- Generated samples show the same effect. For a large initial noise the average sample from a fixed noise has too little variance in the directions of small variance (Result 5.1).
- The one equivalent used here is known. The source assumes that the equivalents hold for its data and uniformly enough in the noise level to integrate over it (Appendix C.1), and calls its statements results. The note is filed as heuristic for that reason.
- The source describes the change also as a ridge penalty, added to the loss, that adapts to the data.
