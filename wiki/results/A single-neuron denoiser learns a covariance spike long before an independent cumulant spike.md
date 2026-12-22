---
type: result
summary: Online SGD on a one-neuron denoiser can find a direction of larger variance from nearly d fresh samples, and finds an independent non-Gaussian one not before the smaller of d over the squared learning rate and d cubed.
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

Let the noised data at one fixed diffusion time follow the [[Mixed cumulant data with one covariance spike and one cumulant spike|mixed cumulant model]], with covariance spike $u$ and cumulant spike $v$. Train the weight $w$ of a [[Single-neuron denoiser with a skip connection|single-neuron denoiser]], with an activation as in [[Denoising nonlinearity with a positive first and a negative third Hermite coefficient]], by [[denoising score matching]] with [[Spherical online SGD|online SGD on the sphere]]. Each step uses one new independent example, so the number of steps $t$ is the number of samples seen. Write $w_t$ for the weight after $t$ steps. The start $w_0$ is uniform on the sphere. Let $d \to \infty$.

1. Let the two latent variables be independent and the learning rate tend to zero. If $n$ is of smaller order than $\min(d/\eta^2, d^3)$, then $\sup_{t \le n} \lvert v^\top w_t \rvert \to 0$ in $L^p$ for every $p \ge 1$. The cumulant spike is not learned.
2. Let $n = \alpha_d d$, where $\alpha_d$ is at least of order $\log^2 d$ and grows at most polynomially, and let $1/\alpha_d \ll \eta \ll 1/\sqrt{\alpha_d}$. Then, with high probability, there are a constant $\iota > 0$ and a training time $t_u \le n$ such that $u^\top w_t \ge \iota$ for $t \ge t_u$. The covariance spike is learned. If in addition the latent variables are positively correlated, and $v^\top w_0$ and $u^\top w_0$ have the same sign, the cumulant spike is also learned within the same $n$ steps.

```quote
with independent latent variables $\lambda^{\mu}$, $\nu^{\mu}$ and learning rate $\eta_{d}\to 0$ as $d\to\infty$, as long as $n=o_{d}\left(\min\left(\frac{d}{\eta^{2}_{d}},d^{3}\right)\right)$, we have that [...] with a number of samples $n=\theta_{d}d$, with $\theta_{d}=\Omega(\log^{2}d)$ and growing at most polynomially in $d$; step size $\eta_{d}$ chosen so that $\frac{1}{\theta_{d}}\ll\eta_{d}\ll\frac{1}{\sqrt{\theta_{d}}}$ pSGD reaches weak recovery in a time $\tau_{u}\leq n$ [...] Moreover, in the case of positive correlation of latent variables $\mathbb{E}\,[\lambda^{\mu}\nu^{\mu}]>0,$ conditioning on having matching sign at initialization: $(v\cdot w_{0})(u\cdot w_{0})>0$, weak recovery is achieved also for the cumulant spike $v$ in a time $\tau_{v}\leq n$.
```

> [!notation]
> - $\alpha_d$ — the number of samples per dimension, $\alpha_d = n/d$; the source writes `θ_d`.
> - $\iota$ — a positive constant that does not depend on the dimension.

## Proof

The source integrates out the denoising noise with Stein's lemma, so that the gradient on the sphere is the input times a function of $w^\top x$. It then expands this function and the density of the data in Hermite polynomials. The covariance spike enters at degree two and an independent cumulant spike at degree four, so close to the start the correlation with $u$ grows at a rate proportional to itself and the correlation with $v$ at a rate proportional to its cube. Correlated latent variables add a term of degree two that joins the two directions. The proof checks the conditions of two earlier propositions on online SGD with two order parameters (Appendix B.6 of the source).

## Remarks

- **What is learned.** The neuron learns a direction in input space, which is a feature. The training set is not fixed: every step takes a new sample. The time is that of training, at one fixed diffusion time. The statement says nothing about generated samples.
- **Compare the two parts at one learning rate.** For a given $\eta$, part 2 covers $d/\eta \ll n \ll d/\eta^2$, and part 1 excludes the cumulant spike as long as $n \ll \min(d/\eta^2, d^3)$. So the covariance spike comes first by a factor of up to $1/\eta$. The source sums this up as nearly $d$ samples against at least $d^3$. In the proposition as it is printed the two numbers belong to different learning rates. The nearly linear one needs an $\eta$ that falls only like a power of $1/\log d$. The cubic one needs an $\eta$ of order $1/d$ or less, for which part 2 asks for more than $d^2$ samples.
- The source gives the learning rate in Propositions 4.3 and 4.6 in ranges that differ by a factor of $d$, and does not comment on this. The range above is the one printed in Proposition 4.6. It agrees with the other if $\eta$ there stands for $d$ times the step size, which is how [[benarous2021online]] writes it.
- The separation of the two times holds for independent latent variables. For correlated ones both spikes are found at the same nearly linear number of samples, so the order depends on how the statistics of low and high degree are tied together in the data.
- In the experiments of the source with Adam and more neurons, both spikes are found, and the covariance spike first (Figures 1 and 3).
