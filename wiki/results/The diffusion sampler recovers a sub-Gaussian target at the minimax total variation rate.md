---
type: result
summary: For sub-Gaussian targets with smoothing bias of order beta, the diffusion sampler built on the empirical denoising minimizer recovers the target at the minimax total variation rate, up to logarithmic factors.
rigor: proved
kind: theorem
provenance: published
source: "[[gao2026local]]"
locator: "Theorem 4.2"
assumes: ["[[Sub-Gaussian target distribution]]", "[[Gaussian smoothing bias of order beta]]"]
independent-of: [target, initialization, objective, algorithm, regime]
about: ["[[Sampling guarantees for diffusion models]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

For every tail parameter $\kappa > 0$ and every bias order $\beta \in (0, 2]$ with constant $L_0$, fix the stopping scale $\mathrm{sigmin} = \tfrac{1}{2} n^{-1/(2\beta + d)}$, the maximum scale $\mathrm{sigmax} = n$ and the tolerance $\delta = n^{-1}$, and let $\hat{\upsilon}$ be the empirical minimizer of [[Empirical denoising risk minimization]] over the deep ReLU class of the source. Then the conditional terminal distribution $\widehat{P}_n$ of the Euler sampler built on $\hat{\upsilon}$ satisfies

$$\sup_{P} \mathbb{E}\,\operatorname{TV}(\widehat{P}_n, P) \le C\, n^{-\beta/(2\beta + d)} (\log n)^{d+5}, \qquad n \ge 3,$$

the supremum over all targets with a [[Sub-Gaussian target distribution|sub-Gaussian tail]] of parameter $\kappa$ and [[Gaussian smoothing bias of order beta|smoothing bias of order $\beta$]] with constant $L_0$. The same bound holds for the terminal distribution of the continuous sampler. Each candidate network has at most $C\, n^{d/(2\beta + d)} (\log n)^{2d+5}$ nonzero parameters, depth at most $C (\log n)^2$ and output norm at most $C \sqrt{\log n}$; its Lipschitz constant and the number of Euler steps are polynomial in $n$.

```quote
Theorem 4.2 (Distribution recovery in total variation). [...] Take $\underline{\sigma}=\tfrac{1}{2}n^{-1/(2\beta+d)},\qquad\overline{\sigma}=n,\qquad\delta=n^{-1},$ and use the estimator and Euler sampler of Theorem 4.1. The sampler's conditional terminal distribution satisfies [...] $\sup_{P\in\mathcal{P}_{\beta}(K,L_{0})}\mathbb{E}\operatorname{TV}(\widehat{P}_{n},P)\leq Cn^{-\beta/(2\beta+d)}(\log n)^{d+5},\qquad n\geq 3.$ [...] Each candidate network has at most $Cn^{d/(2\beta+d)}(\log n)^{2d+5}$ nonzero parameters, depth at most $C(\log n)^{2}$, and output norm at most $C\sqrt{\log n}$. [...]
```

> [!notation]
> - $\widehat{P}_n$ — the conditional terminal distribution of the Euler sampler built on the fitted predictor $\hat{\upsilon}$: the law the sampler outputs conditioned on the sample, for a sample of size $n$. The source writes it as the terminal law of the Euler grid, with the fitted predictor under a tilde in the source's notation.
> - $\hat{\upsilon}$ — the fitted noise predictor, as [[Empirical denoising risk minimization]] declares it.
> - $\mathrm{sigmin}$, $\mathrm{sigmax}$ — the stopping scale and the maximum noise scale of training, as [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]] declares them.
> - $\beta$ — the order of the smoothing bias: the exponent of the noise scale in the bound.
> - $\kappa$ — the tail parameter of the sub-Gaussian target: the scale at which the exponential moment is bounded by two. The source writes it `K`; the wiki reserves $K$ for a kernel.
> - $s$ — the order of the Hölder smoothness of the density on the cube, greater than two. The integer order of the derivatives that the Hölder norm bounds is one below the ceiling of $s$.
> - $q$ — the data distribution: the distribution that the sampler is meant to draw a sample from.
> - $C$ — a constant depending only on $d$, $\kappa$, $L_0$ and $\beta$; its value changes from line to line.

## Proof

In the source, Sections 7.2–7.3, through the oracle inequality of Lemma 6.1. The estimator's expected integrated squared denoising error is at most $C\{n^{-2} + \mathrm{sigmin}^{-d}(\log n)^{2d+10}/n\}$ uniformly over the class (Theorem 4.1 of the source, from the covering entropy of the training class and the approximation of [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]]); the square root of this bound is the expected total variation error in sampling the smoothed target $q_{\mathrm{sigmin}}$, by [[The total variation distance of the diffusion sampler is bounded by its score error]]. The distance from the smoothed target to the original target is at most $L_0 \mathrm{sigmin}^\beta / 2$ by the smoothing bias condition. Balancing the two at $\mathrm{sigmin} \asymp n^{-1/(2\beta+d)}$ gives the rate. The lower bound of Theorem 4.3 of the source, proved in Appendix F by Assouad's lemma over a family of bump densities, matches the exponent.

## Remarks

- The source writes the class of targets with tail $\le K$ and bias $\le L_0 \sigma^\beta$ as `\mathcal{P}_{\beta}(K,L_{0})`; this note names its two conditions by their notes. The source writes the complex and terminal laws `Q_{\hat{\upsilon}}` and `\widetilde{Q}_{\hat{\upsilon}}`, the continuous and the Euler terminal distributions; this note names the one it states, $\widehat{P}_n$.
- The rate is minimax optimal over the class when the tail and bias bounds are large enough: Theorem 4.3 of the source gives, for $\kappa \ge \kappa_\star$ and $L_0 \ge L_\star$ with constants depending only on $d$ and $\beta$, a lower bound $c\, n^{-\beta/(2\beta+d)}$ for the expected total variation error of every measurable estimator based on $n$ observations and arbitrary auxiliary randomization (Appendix F of the source proves it by a packing argument).
- The stopping scale trades the two errors: the statistical term grows as the scale shrinks, like $\mathrm{sigmin}^{-d/2}$ up to logarithms, and the smoothing bias shrinks like $\mathrm{sigmin}^\beta$; the choice $\mathrm{sigmin} \asymp n^{-1/(2\beta+d)}$ balances them. Here $\beta \in (0, 2]$ is the order of the smoothing bias, not a smoothness on the support, which the [[Holder density bounded away from zero on the unit cube]] condition measures by $s$.
- The guarantee is for the global empirical minimizer over a specified deep ReLU class; the source says nothing about what an optimizer finds, and the class depends on the target only through the fixed budgets of its definition.
- The rate carries logarithmic factors and is stated in fixed dimension; the constant degrades as the tail bound $\kappa$ or the bias bound $L_0$ shrinks.