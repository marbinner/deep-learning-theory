---
type: result
summary: Online SGD on a one-neuron denoiser can find a direction of larger variance from nearly d fresh samples, and finds an independent non-Gaussian one much later at the same learning rate, at small learning rates not before d cubed.
rigor: proved
kind: proposition
provenance: published
source: "[[bardone2026theory]]"
locator: "Section 4.2, Proposition 4.6"
assumes: ["[[Mixed cumulant data with one covariance spike and one cumulant spike]]", "[[Single-neuron denoiser with a skip connection]]", "[[Denoising nonlinearity with a positive first and a negative third Hermite coefficient]]", "[[Denoising score matching]]", "[[Spherical online SGD]]", "[[Uniform initialization on the sphere]]", "[[Sample size a polynomial multiple of the dimension]]", "[[Gaussian noising of a data distribution]]"]
independent-of: []
architectures: ["[[Diffusion models]]"]
models: ["[[Learning a single neuron]]"]
shows: ["[[Simplicity-to-complexity learning order]]"]
about: ["[[Why diffusion models generalize]]"]
review: draft
---

Let the data follow the [[Mixed cumulant data with one covariance spike and one cumulant spike|mixed cumulant model]], with covariance spike $u$ and cumulant spike $v$, both of positive strength, and let them be noised at one fixed diffusion time. Train the weight $w$ of a [[Single-neuron denoiser with a skip connection|single-neuron denoiser]], with an activation as in [[Denoising nonlinearity with a positive first and a negative third Hermite coefficient]], by [[denoising score matching]] with [[Spherical online SGD|online SGD on the sphere]]. Each step uses one new independent example, so the number of steps $t$ is the number of samples seen. Write $w_t$ for the weight after $t$ steps and $\eta$ for the learning rate, the factor of the gradient in the update. The start $w_0$ is uniform on the sphere. Let $d \to \infty$.

1. Let the two latent variables be independent and let $\eta d \to 0$. If $n$ is of smaller order than $\min(1/(\eta^2 d), d^3)$, then $\sup_{t \le n} \lvert v^\top w_t \rvert \to 0$ in $L^p$ for every $p \ge 1$. The cumulant spike is not learned.
2. Let $n = \alpha_d d$, where $\alpha_d$ is at least of order $\log^2 d$ and grows at most polynomially, and let $1/\alpha_d \ll \eta d \ll 1/\sqrt{\alpha_d}$. Then there is a constant $\iota > 0$ such that, with high probability, $\lvert u^\top w_t \rvert \ge \iota$ from a training time $t_u \le n$ on. The covariance spike is learned. If in addition the latent variables are positively correlated, and $v^\top w_0$ and $u^\top w_0$ have the same sign, the cumulant spike is also learned within the same $n$ steps.

```quote
with independent latent variables $\lambda^{\mu}$, $\nu^{\mu}$ and learning rate $\eta_{d}\to 0$ as $d\to\infty$, as long as $n=o_{d}\left(\min\left(\frac{d}{\eta^{2}_{d}},d^{3}\right)\right)$, we have that [...] with a number of samples $n=\theta_{d}d$, with $\theta_{d}=\Omega(\log^{2}d)$ and growing at most polynomially in $d$; step size $\eta_{d}$ chosen so that $\frac{1}{\theta_{d}}\ll\eta_{d}\ll\frac{1}{\sqrt{\theta_{d}}}$ pSGD reaches weak recovery in a time $\tau_{u}\leq n$ [...] Moreover, in the case of positive correlation of latent variables $\mathbb{E}\,[\lambda^{\mu}\nu^{\mu}]>0,$ conditioning on having matching sign at initialization: $(v\cdot w_{0})(u\cdot w_{0})>0$, weak recovery is achieved also for the cumulant spike $v$ in a time $\tau_{v}\leq n$.
```

> [!notation]
> - $\alpha_d$ — the number of samples per dimension, $\alpha_d = n/d$; the source writes `θ_d`.
> - $\iota$ — a positive constant that does not depend on the dimension.

## Proof

The source integrates out the denoising noise with Stein's lemma, so that the gradient on the sphere is the input times a function of $w^\top x$. It then expands this function and the density of the data in Hermite polynomials. The covariance spike enters at degree two and an independent cumulant spike at degree four, so close to the start the correlation with $u$ grows at a rate proportional to itself and the correlation with $v$ at a rate proportional to its cube. Correlated latent variables add a term of degree two that joins the two directions. The proof checks the conditions of two earlier propositions on online SGD with two order parameters, Propositions 3 and 4 of [[bardone2024sliding]], and applies them (Appendix B.6 of the source).

## Remarks

- **What is learned.** The neuron learns a direction in input space, which is a feature. The training set is not fixed: every step takes a new sample. The time is that of training, at one fixed diffusion time. The statement says nothing about generated samples.
- **Compare the two parts at one learning rate.** For a given $\eta$, part 2 covers $1/\eta \ll n \ll 1/(\eta^2 d)$, and part 1 excludes the cumulant spike as long as $n \ll \min(1/(\eta^2 d), d^3)$. So the covariance spike comes first by a factor of up to $1/(\eta d)$. The source sums this up as nearly $d$ samples against at least $d^3$. These two numbers belong to different learning rates. The nearly linear one needs an $\eta d$ that falls only like a power of $1/\log d$. The cubic one needs an $\eta d$ of order $1/d$ or less, for which part 2 asks for more than $d^2$ samples.
- **The bound $1/(\eta^2 d)$ is where the analysis ends.** After about that many steps the noise of the steps outweighs the drift, and the proof says nothing more. It is not a time at which the cumulant spike is found ([[bardone2024sliding]], Section 3.2).
- **The learning rate is written in another way in the source.** The proposition prints `η_d` where this note has $\eta d$. The two propositions that its proof applies are stated for an update that multiplies the gradient by `δ/d`, with the ranges for `δ` ([[bardone2024sliding]], Eq. 4), so `η_d` in the quote has to be read as $d$ times the learning rate. The range of part 2 is then $1/n \ll \eta \ll 1/\sqrt{nd}$, the one that the source gives for a single spike in Proposition 4.3 ([[The diffusion information exponent sets the sample size at which online SGD finds a spike]]). Read with the update that the source prints, in which `η_d` multiplies the gradient (Eq. 8), the two propositions would differ by a factor of $d$.
- The source states part 2 for $u^\top w_t$ without the absolute value. The law of the data does not change when both spikes change sign, so from a uniform start the correlation is as likely to be negative as positive. The earlier proof uses this symmetry to assume a positive start ([[bardone2024sliding]], Appendix A.3.2).
- Noise at a fixed diffusion time keeps the model: it only multiplies the strengths of the two spikes by the same constant below one.
- The separation of the two times holds for independent latent variables. For correlated ones both spikes are found at the same nearly linear number of samples, so the order depends on how the statistics of low and high degree are tied together in the data. Their correlation puts a cross term of the two spikes into the covariance ([[bardone2024sliding]], Section 4.2).
- In the experiments of the source with Adam and more neurons, both spikes are found, and the covariance spike first (Figures 1 and 3).
