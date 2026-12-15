---
type: result
summary: "On the VE CIFAR-10 model, the source's power-7 noise-level schedule nearly equalizes the per-step truncation error, and the FID improves further at exponents 5 to 10; the source uses 7."
rigor: empirical
provenance: published
source: "[[karras2022elucidating]]"
locator: "Section 3, Eq. (5) (= Eq. (269) in Appendix D.1), Figure 13, Appendix D.1"
assumes: ["[[CIFAR-10]]", "[[Bounded local truncation error of a first order solver]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Diffusion models]]"]
review: draft
---

Measure the local truncation error of the [[Probability flow ODE|probability flow ODE]] sampler of a [[Diffusion models|diffusion model]] at every step, and choose the noise-level schedule of Eq. (5) of the source — the sequence $\{\mathrm{sig}_i\}$ that resamples the noise levels with the warp function $\mathrm{warp}$ — to balance it. For the VE-based CIFAR-10 model, with the uniform-in-$\mathrm{sig}$ discretization of Figure 13a, Euler's method gives a root mean square error of about $0.56$ at low noise levels ($\mathrm{sig} \le 0.5$) and much smaller ones at high noise levels; the curves are for $N = 64$ steps. Increasing the exponent $\rho$ reduces the error at low noise levels and increases it at high ones, and approximate balance is achieved at $\rho = 2$, with an RMSE still around $0.03$. Heun's method reaches a nearly constant RMSE in $[0.0030, 0.0045]$ across the noise levels at $\rho = 3$, which the source calls very close to optimal for the raw numerical error. For generating novel images, however, the FID improves further for $\rho > 3$ (Appendix D.1), and the source says $\rho$ in the range $5$ to $10$ performs much better for sampling images (Section 3), which corresponds to intentionally introducing error at high noise levels to reduce it at low ones; the source uses $\rho = 7$ in all its other experiments, having found it to perform reasonably well in all cases.

```quote
We see that increasing $\rho$ reduces the error for low noise levels ($\sigma<10$) while increasing it for high noise levels ($\sigma>10$). [...] Most remarkably, the red curve shows almost constant $\text{RMSE}\in[0.0030,0.0045]$. This means that the combination of Eq. 269 and Heun's method is, in fact, very close to optimal with $\rho=3$. [...] From the plot, we can see that even though $\rho=3$ leads to relatively good FID, it can be reduced further by choosing $\rho>3$. [...] In general, we have found $\rho=7$ to perform reasonably well in all cases, and use this value in all other experiments.
```

> [!notation]
> - $\rho$ — the polynomial exponent of the noise-level schedule: the warp function is $\mathrm{warp}$, which places the steps near $\mathrm{sigmin}$ closer together and the steps near $\mathrm{sigmax}$ farther apart as $\rho$ grows. The source writes `$\rho$`.
> - $\mathrm{sig}_i$ — the noise level at step $i$ of the sampler: the standard deviation of the Gaussian noise of the state at step $i$. The source writes `$\boldsymbol{\sigma}_i$`; the wiki reserves $\sigma$, so the level gets an upright name, as in [[Empirical denoising risk minimization]].
> - $\tau_i$ — the local truncation error of step $i$: the difference between the true solution of the ODE at step $i$ and the one the solver computes from the state at step $i-1$. The source writes `$\boldsymbol{\tau}_{i}=\boldsymbol{x}^{\star}_{i}-\boldsymbol{x}_{i}$`.
> - $\mathrm{RMSE}$ — the root mean square error of the local truncation error, divided by the square root of the dimension: $\lVert\tau_i\rVert/\sqrt{\dim\tau_i}$.
> - $N$ — the number of steps of the sampler; the measurements are at $N = 64$.
> - $\mathrm{sigmin}$, $\mathrm{sigmax}$ — the lowest and highest noise levels the schedule uses.
> - $\mathrm{siglo}$, $\mathrm{sighi}$ — the lowest and highest noise levels the model supports; the source sets $\mathrm{sigmin} = \max(\mathrm{siglo}, 0.002)$ and $\mathrm{sigmax} = \min(\mathrm{sighi}, 80)$.
> - $\mathrm{warp}$ — the warp function of the schedule: the monotonically increasing function whose values the noise levels resample; the source writes it `$w$` with $w(z) = z^{\rho}$.

## Method

The local truncation error is measured with the VE-based CIFAR-10 model of Song et al. For a given noise level $\mathrm{sig}_i$ of the source's schedule, the source sets $t_i = \mathrm{sig}^{-1}(\mathrm{sig}_i)$ and chooses a step $t_{i-1} > t_i$ depending on the case, samples the state at step $i-1$ from the noisy data distribution at level $\mathrm{sig}_{i-1}$, estimates the true state at step $i$ by performing $200$ Euler steps over uniformly chosen subintervals between $t_{i-1}$ and $t_i$, and plots the mean and standard deviation of the root mean square error $\lVert\tau_i\rVert/\sqrt{\dim\tau_i}$ over $200$ random samples of that state, as a function of $\mathrm{sig}_i$. The curves of Figure 13a are for Euler's method, the curves of Figure 13b for Heun's method; the dots in Figure 13c mark the value of $\rho$ used in all other experiments of the paper.

## Remarks

- The truncation-error measurement is for the VE-based CIFAR-10 model; the FID against $\rho$ of Figure 13c is for several models and several $N$. The source says many of its parameter values may need to be re-adjusted for higher resolution datasets (Section 6).
- The measurements are of the raw numerical error, the component-wise deviation in RGB space, not of the sample quality: for generating novel images the source plots the FID against $\rho$ and finds it improves beyond the exponent that equalizes the truncation error (Section 3, Figure 13c).
- The local truncation error is nearly constant across the samples, so the source concludes that there would be no benefit in varying the schedule on a per-sample basis (Appendix D.1, Figure 13a).
- The result does not name an optimal step count: the source shows the FID at several values of $N$ (Figure 13c) and uses $\rho = 7$ at every $N$ it tests, but does not state a law for the step count.
- The source reports no guarantee in a distributional metric such as total variation or Wasserstein for the schedule it chooses.