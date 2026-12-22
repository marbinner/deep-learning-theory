---
type: result
summary: Online SGD on a single-neuron denoiser finds one planted direction after about d to the power of the diffusion information exponent minus one fresh samples, up to logarithms, and not before (after about d samples if the exponent is one).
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

Let the noised data at one fixed diffusion time differ from a standard Gaussian [[Noised data that differ from a standard Gaussian in one sub-Gaussian direction|along one direction]] $v$, and let $\kappa$ be the [[diffusion information exponent]] of these data with the activation of a [[Single-neuron denoiser with a skip connection|single-neuron denoiser]]. Train the weight $w$, whose value after $t$ steps is $w_t$, by [[denoising score matching]] with [[Spherical online SGD|online SGD on the sphere]], one new independent example at each step, from a uniform start $w_0$, under [[Denoising gradient on the sphere that points to the spike and has bounded moments]]. Let $n$ be the number of steps, and $\eta$ the learning rate.

- **After enough steps the direction is found.** Let $1/n \ll \eta \ll 1/\sqrt{n d}$ and

$$n \gg d \ \ (\kappa = 1), \qquad n \gg d \log^2 d \ \ (\kappa = 2), \qquad n \gg d^{\kappa - 1} \log^2 d \ \ (\kappa \ge 3).$$

Then $\lvert v^\top w_n \rvert \to 1$ as $d \to \infty$, in probability and in $L^p$ for every $p \ge 1$.

- **After far fewer steps it is not.** Let $\eta = O(1/d)$ for $\kappa \le 2$ and $\eta = O(1/\sqrt{n d})$ for $\kappa \ge 3$, and

$$n \ll d \ \ (\kappa = 1), \qquad n \ll d \log d \ \ (\kappa = 2), \qquad n \ll d^{\kappa - 1} \ \ (\kappa \ge 3).$$

Then $\sup_{t \le n} \lvert v^\top w_t \rvert \to 0$ in the same senses.

```quote
then the application of $\hat{n}(d,k^{*})$ steps of projected gradient descent with step size $\eta_{d}$ satisfying
$$\frac{1}{\hat{n}}\ll\eta_{d}\ll\frac{1}{\sqrt{\hat{n}d}}$$
[...]
starting from isotropic initialization $w\sim\text{Unif}(\mathbb{S}^{d-1})$ leads to:
$$\lim_{d\to\infty}|v\cdot w(\hat{n}(d,k^{*}))|=1.$$
[...]
Together, propositions 4.3 and 4.4 show how the diffusion information exponent $k^{\star}$ governs the sample complexity of online SGD: the model can only recover the planted direction $v$ after it has seen a number of samples roughly on the order of $d^{k^{*}-1}$, and not before. For our setting given by eq. 6 with $\beta_{u}=0,\beta_{v}>0$, we find $k^{*}=4$, meaning that recovery of the cumulant spike takes a number of samples larger than cubic in the dimension.
```

> [!notation]
> - $\kappa$ — the diffusion information exponent.
> - $v$ — the unit direction along which the noised data differ from a standard Gaussian.

## Proof

The source shows that the denoising loss of this model, once the noise is integrated out, meets the conditions of [[benarous2021online]]. It then applies their two theorems on online SGD on the sphere (Theorems 1.3 and 1.4 there), whose statements for single-index targets are [[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]] and [[Online SGD fails below the information-exponent threshold]] (Appendix B.5 of the source).

## Remarks

- **What is learned.** The neuron learns a direction in input space, a feature. Every step takes a new sample, so there is no training set to memorize. The time is that of training, at one fixed diffusion time.
- For data whose only structure is a direction of larger variance $\kappa = 2$, and nearly linearly many samples suffice. For the cumulant spike of [[Mixed cumulant data with one covariance spike and one cumulant spike]] without a covariance spike $\kappa = 4$, and the number is cubic up to logarithms.
- The number belongs to online SGD, not to the problem. The source points out that a polynomial-time algorithm is expected to find the cumulant spike from about $d^{\kappa/2}$ samples, and that even this would not explain how early the U-Net of [[A U-Net denoiser fits real images no better than Gaussian samples for its first thousand steps]] leaves the Gaussian behind.
- **The lower thresholds are those of the theorem that the source applies.** The source writes both parts with one symbol, `n̂`, which it defines as any number above the upper threshold. Read literally, the second part would then contradict the first. The bounds above are those of Theorem 1.4 of [[benarous2021online]], of which the source calls its Proposition 4.4 a corollary. They leave a gap of at most $\log^2 d$ to the first part.
- The gradient is assumed to point to the spike only at positive correlations, and [[benarous2021online]] starts on the half of the sphere where the correlation is positive. The source starts on the whole sphere. Where the population loss is even in the correlation, as for the two spikes of the mixed cumulant model, the two starts are equivalent by symmetry. For other data the source does not say what happens after a negative start.
