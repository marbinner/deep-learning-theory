---
type: result
summary: For Hölder densities on the unit cube bounded away from zero, the diffusion sampler built on the empirical denoising minimizer recovers the target at the classical minimax total variation rate, up to logarithmic factors.
rigor: proved
kind: theorem
provenance: published
source: "[[gao2026local]]"
locator: "Theorem 4.4"
assumes: ["[[Holder density bounded away from zero on the unit cube]]"]
independent-of: [target, initialization, objective, algorithm, regime]
about: ["[[Sampling guarantees for diffusion models]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

For every smoothness order $s > 2$, tail parameter $\kappa > 0$ and density bound $M$, with the target law $P$ in the class of [[Holder density bounded away from zero on the unit cube]], take the grid width $r = 2^{-2 - \lceil (\log_2 n)/(2s + d) \rceil}$, the stopping scale $\mathrm{sigmin} = r^s$ and the maximum scale $\mathrm{sigmax} = n$, and let $\hat{\upsilon}$ be the empirical minimizer of [[Empirical denoising risk minimization]] over the deep ReLU class of the source with the budgets of its Theorem 5.2. Then there is a deterministic Euler grid, common to the class and all targets, with at most $n^{C}$ steps, such that the conditional terminal distribution $\widehat{P}_n$ of the Euler sampler built on $\hat{\upsilon}$ satisfies

$$\sup_{P} \mathbb{E}\,\operatorname{TV}(\widehat{P}_n, P) \le C'\, n^{-s/(2s + d)} (\log n)^{d+5},$$

the supremum over all targets of the class, for every $n$ above a constant depending only on $d$, $s$, $\kappa$ and $M$. The same bound holds for the terminal distribution of the continuous sampler.

```quote
Theorem 4.4 (Distribution recovery for Hölder densities on $[0,1]^{d}$ ). [...] There exist constants $C,c,C^{\prime}>0$ and an integer $n_{0}\geq 3$, depending only on $d,s,\kappa,M$, with the following property. For $n\geq n_{0}$, write $L=\log n$ and take $r=2^{-2-\lceil(\log_{2}n)/(2s+d)\rceil},\qquad\underline{\sigma}=r^{s},\qquad\overline{\sigma}=n.$ [...] There is a deterministic Euler grid $\mathcal{U}$, common to the class and all targets, with at most $n^{C^{\prime}}$ steps, such that the Euler sampler's conditional terminal distribution satisfies [...] $\sup_{P\in\mathcal{P}_{s}(\mathcal{D},\kappa,M)}\mathbb{E}\operatorname{TV}(\widehat{P}_{n},P)\leq C^{\prime}n^{-s/(2s+d)}(\log n)^{d+5}.$ [...]
```

> [!notation]
> - $\widehat{P}_n$ — the conditional terminal distribution of the Euler sampler built on the fitted predictor $\hat{\upsilon}$, as [[The diffusion sampler recovers a sub-Gaussian target at the minimax total variation rate]] declares it.
> - $\hat{\upsilon}$ — the fitted noise predictor of [[Empirical denoising risk minimization]].
> - $\mathrm{sigmin}$, $\mathrm{sigmax}$ — the stopping scale and the maximum noise scale of training, as [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]] declares them.
> - $r$ — the width of the single spatial grid on the cube, as [[A ReLU network approximates the denoiser of a cube density with size inverse to the grid width to the d]] declares it; the stopping noise scale is $r^s$.
> - $s$ — the order of the Hölder smoothness of the density on the cube, greater than two. The integer order of the derivatives that the Hölder norm bounds is one below the ceiling of $s$.
> - $\kappa$ — the lower bound on the density on the cube.
> - $M$ — the upper bound on the Hölder norm of the density.
> - $\beta$ — the order of the smoothing bias: the exponent of the noise scale in the bound.
> - $C'$ — the constant of the rate and of the step count, depending only on $d$, $s$, $\kappa$ and $M$; its value changes from line to line.

## Proof

In the source, Sections 7.4 and Appendix F. The approximation of [[A ReLU network approximates the denoiser of a cube density with size inverse to the grid width to the d]] gives a network of size of order $r^{-d}$ with integrated squared denoising error of order $r^{2s}$ at the stopping scale $r^s$; the empirical minimizer over that class has expected integrated squared error of order $r^{-d}/n$ by the oracle inequality of Lemma 6.1 of the source, because the covering entropy of the class is logarithmic in its size. Balancing $r^{-d}/n$ against $r^{2s}$ at $r \asymp n^{-1/(2s+d)}$ gives the statistical term; the smoothing bias of the cube class is of first order in the scale, and the initialization and discretization terms are of order $n^{-2}$ (Section 4.2 of the source). The square root of the bound and the bound on the bias give the total variation rate. The lower bound of order $n^{-s/(2s+d)}$ for the class is proved in Appendix F of the source by a packing of mean-zero bump densities around the uniform density, at a separation of order $n^{-1/(2s+d)}$, and Assouad's lemma for metric losses.

## Remarks

- The source writes the grid `\mathcal{U}`, the class `\mathcal{P}_{s}(\mathcal{D},\kappa,M)` and the terminal law `\widetilde{Q}_{\hat{\upsilon}}`; this note names the class by [[Holder density bounded away from zero on the unit cube]], names the grid in words and names the terminal law $\widehat{P}_n$ as [[The diffusion sampler recovers a sub-Gaussian target at the minimax total variation rate]] does.
- The exponent $s/(2s+d)$ is the classical minimax exponent for expected total variation error on a bounded domain when the class contains a Hölder neighborhood of the uniform density, that is, when $\kappa \in (0, 1)$ and $M$ is above the Hölder norm of the constant function one on the cube; the source cites Polyanskiy and Wu (2025, Sec. 32.4) for the classical exponent and proves the matching lower bound for the class itself in Appendix F.
- Smoothness on the support improves the rate despite the first-order boundary bias: the Gaussian smoothing carries mass across a face of the cube, which costs a first-order total variation bias (Section 4.2 of the source), but the stopping scale $r^s$ with $r$ of order $n^{-1/(2s+d)}$ balances the bias against the statistical term, and the paper's explanation is that the distinction between the two constructions explains how the TV rate improves despite the bias (Section 8 of the source). Applying [[The diffusion sampler recovers a sub-Gaussian target at the minimax total variation rate]] with $\beta = 1$ instead would give only $n^{-1/(d+2)}$.
- The guarantee is for the global empirical minimizer over a specified deep ReLU class; the source says nothing about what an optimizer finds. The constant degrades as the density lower bound $\kappa$ shrinks or the smoothness $s$ approaches two.