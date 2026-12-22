---
type: result
summary: Online SGD on a single-neuron denoiser finds one planted direction after about d to the power of the diffusion information exponent minus one fresh samples, up to logarithms, and not before.
rigor: proved
kind: proposition
provenance: published
source: "[[bardone2026theory]]"
locator: "Section 4.1, Propositions 4.3 and 4.4"
assumes: ["[[Noised data that differ from a standard Gaussian in one sub-Gaussian direction]]", "[[Single-neuron denoiser with a skip connection]]", "[[Denoising gradient on the sphere that points to the spike and has bounded moments]]", "[[Denoising score matching]]", "[[Spherical online SGD]]", "[[Uniform initialization on the sphere]]", "[[Sample size a polynomial multiple of the dimension]]", "[[Gaussian noising of a data distribution]]"]
uses: ["[[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]]", "[[Online SGD fails below the information-exponent threshold]]"]
independent-of: []
architectures: ["[[Diffusion models]]"]
models: ["[[Learning a single neuron]]"]
quantity: ["[[Diffusion information exponent]]"]
about: ["[[Information exponent]]"]
review: draft
---

Let the noised data at one fixed diffusion time differ from a standard Gaussian [[Noised data that differ from a standard Gaussian in one sub-Gaussian direction|along one direction]] $v$, and let $\kappa$ be the [[diffusion information exponent]] of these data with the activation of a [[Single-neuron denoiser with a skip connection|single-neuron denoiser]]. Train the weight $w$, whose value after $t$ steps is $w_t$, by [[denoising score matching]] with [[Spherical online SGD|online SGD on the sphere]], one new independent example at each step, from a uniform start $w_0$, under [[Denoising gradient on the sphere that points to the spike and has bounded moments]]. Let $\hat n$ be a number of steps with

$$\hat n \gg d \ \ (\kappa = 1), \qquad \hat n \gg d \log^2 d \ \ (\kappa = 2), \qquad \hat n \gg d^{\kappa - 1} \log^2 d \ \ (\kappa \ge 3).$$

- **After $\hat n$ steps the direction is found.** If $1/\hat n \ll \eta \ll 1/\sqrt{\hat n d}$, then $\lvert v^\top w_{\hat n} \rvert \to 1$ as $d \to \infty$, in probability and in $L^p$ for every $p \ge 1$.
- **After far fewer steps it is not.** If $n$ is of smaller order than $\hat n$, with $\eta = O(1/d)$ for $\kappa \le 2$ and $\eta = O(1/\sqrt{n d})$ for $\kappa \ge 3$, then $\sup_{t \le n} \lvert v^\top w_t \rvert \to 0$ in the same senses.

```quote
Together, propositions 4.3 and 4.4 show how the diffusion information exponent $k^{\star}$ governs the sample complexity of online SGD: the model can only recover the planted direction $v$ after it has seen a number of samples roughly on the order of $d^{k^{*}-1}$, and not before. For our setting given by eq. 6 with $\beta_{u}=0,\beta_{v}>0$, we find $k^{*}=4$, meaning that recovery of the cumulant spike takes a number of samples larger than cubic in the dimension.
```

> [!notation]
> - $\kappa$ — the diffusion information exponent.
> - $v$ — the unit direction along which the noised data differ from a standard Gaussian.
> - $\hat n$ — a number of steps, and so of samples, above the threshold of the statement.

## Proof

The source shows that the denoising loss of this model, once the noise is integrated out, meets the conditions of [[benarous2021online]]. It then applies their two theorems on online SGD on the sphere (Theorems 1.3 and 1.4 there), whose statements for single-index targets are [[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]] and [[Online SGD fails below the information-exponent threshold]] (Appendix B.5 of the source).

## Remarks

- **What is learned.** The neuron learns a direction in input space, a feature. Every step takes a new sample, so there is no training set to memorize. The time is that of training, at one fixed diffusion time.
- For data whose only structure is a direction of larger variance $\kappa = 2$, and nearly linearly many samples suffice. For the cumulant spike of [[Mixed cumulant data with one covariance spike and one cumulant spike]] without a covariance spike $\kappa = 4$, and the number is cubic up to logarithms.
- The number belongs to online SGD, not to the problem. The source points out that a polynomial-time algorithm is expected to find the cumulant spike from about $d^{\kappa/2}$ samples, and that even this would not explain how early the U-Net of [[A U-Net denoiser fits real images no better than Gaussian samples for its first thousand steps]] leaves the Gaussian behind.
- The source prints the two thresholds with one symbol, so it does not say whether the logarithms are needed. In [[benarous2021online]] the lower threshold has one logarithm for $\kappa = 2$ and none for $\kappa \ge 3$.
