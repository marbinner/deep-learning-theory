---
type: result
summary: The output of the discrete-time probability flow ODE sampler is within a total variation distance of the data bounded by d log^4 T over T, plus terms in the score error and the Jacobian error of the estimate.
rigor: proved
kind: theorem
provenance: published
source: "[[li2024sharp]]"
locator: "Theorem 1, Eq. (22)"
assumes: ["[[Denoising diffusion sampler (definition)]]", "[[Probability flow ODE]]", "[[Averaged L2 score error of the sharp convergence theory]]", "[[Bounded support of the data distribution]]", "[[Two phase noise schedule of the sharp convergence theory]]"]
independent-of: [objective, regime]
about: ["[[Sampling guarantees for diffusion models]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

Consider the [[Denoising diffusion sampler (definition)|denoising diffusion sampler]] with $T$ steps, run on the [[Probability flow ODE]] of the source with the two-phase schedule of [[Two phase noise schedule of the sharp convergence theory]]. Suppose the score estimate used at every step is [[Averaged L2 score error of the sharp convergence theory|accurate in mean squared $L^2$ to $\varepsilon_{\mathrm{score}}$ when averaged over the steps]], as in Assumption 1 of the source, and that its Jacobian differs from that of the true score by at most $\varepsilon_{\mathrm{Jacobi}}$ on the average over the steps, as in Assumption 2 of the source. Suppose further that the data distribution has [[Bounded support of the data distribution|support in a ball]] whose radius grows as a power of $T$. Then the total variation distance between the sampler's output $\hat q_T$ and the data law at the last forward step $q_1$ satisfies

$$\operatorname{TV}(\hat q_T, q_1) \le C_1 \frac{d \log^4 T}{T} + C_1 \sqrt{d \log^4 T}\, \varepsilon_{\mathrm{score}} + C_1 d \log^2 T\, \varepsilon_{\mathrm{Jacobi}},$$

provided $T \ge C_2 d^2 \log^5 T$, for universal constants $C_1, C_2$ that the source does not make explicit.

```quote
Theorem 1. Suppose that (20) holds true. Assume that the score estimates $s_{t}(\cdot)$ $(1\leq t\leq T)$ satisfy Assumptions 1 and 2. Then the sampling process (12) with the learning rate schedule (21) satisfies [...] $\displaystyle\mathsf{TV}\big(q_{1},p_{1}\big)\leq C_{1}\frac{d\log^{4}T}{T}+C_{1}\sqrt{d\log^{4}T}\,\varepsilon_{\mathsf{score}}+C_{1}d(\log^{2}T)\varepsilon_{\mathsf{Jacobi}}$ [...] for some universal constants $C_{1}>0$, provided that $T\geq C_{2}d^{2}\log^{5}T$ for some large enough constant $C_{2}>0$.
```

> [!notation]
> - $\operatorname{TV}$ — the total variation distance between two distributions on $\mathbb{R}^d$, a number in $[0, 1]$.
> - $\hat q_T$ — the distribution of the sampler's output at its final time, on the clock of [[Denoising diffusion sampler (definition)]]: the source's `p_1`.
> - $q_1$ — the law of the data at the last step of the forward chain, $X_1 \sim q_1$: the source's target. The source says $X_1$ and the clean data $X_0$ are very close for its choice of $\alpha_1$, so converging to $q_1$ is practically relevant to converging to the data.
> - $T$ — the number of steps of the sampler: the sampler runs its $T$ steps from the noise at $t = T$ to the data at $t = 1$, on the forward chain's index, and its output has no time index left.
> - $\varepsilon_{\mathrm{score}}$ — the $\ell_2$ score estimation error, averaged over the steps: the square root of the mean over the $T$ steps of the expected squared distance between the score estimate and the true score (Assumption 1). The source writes `$\varepsilon_{\mathsf{score}}$`.
> - $\varepsilon_{\mathrm{Jacobi}}$ — the Jacobian estimation error, averaged over the steps: the mean over the $T$ steps of the expected distance between the Jacobian of the score estimate and that of the true score (Assumption 2). The source writes `$\varepsilon_{\mathsf{Jacobi}}$`.
> - $\varepsilon$ — the target accuracy on the total variation distance, in the iteration complexity of the Remarks.
> - $C_1$, $C_2$ — the universal constants of the bound, unspecified.

## Proof

In the source, Section 5.2. The proof is discrete-time and elementary, and the source says its analysis framework directly tackles the discrete-time processes without resorting to any toolbox of SDEs and ODEs tailored to the continuous-time limits (Abstract; Section 3, opening paragraph). It bounds the total variation distance by the expected squared deviation of the sampler's trajectory from the exact reverse trajectory, term by term over the steps, with the two-phase schedule controlling the growth of the deviation, and closes with the assumptions on the score and Jacobian errors.

## Remarks

- The source writes the sampler's law as `p_1` and the data law as `q_1`, on its own clock that runs from the noise at $t = T$ to the data at $t = 1$; this note writes the sampler's law as $\hat q_T$, on the clock of [[Denoising diffusion sampler (definition)]], and keeps the source's $q_1$ for the data law at the last forward step.
- The two error assumptions are averages over the $T$ steps, not bounds at every step: Assumption 1 bounds the mean squared $\ell_2$ error over the steps, and Assumption 2 the mean Jacobian error. This differs from [[L2-accurate score estimate]], which states its bound at every step; [[Averaged L2 score error of the sharp convergence theory]] is the condition of the same shape that is averaged over the steps, and is the one the result assumes.
- The source's example of Section 3.2 shows that for one step of the reverse process, on Gaussian data, a periodic perturbation of the score at that step makes the step's output discrete and its total variation distance from the target one while the score error is arbitrarily small. The Jacobian assumption is what the proof needs to keep the deterministic trajectory from deviating (Section 3.2).
- The score estimate is taken as given: the source assumes access to faithful estimates of the score functions and says nothing about the training that produces them, disentangling the score learning phase from the data generation phase (Section 3.1).
- The source compares its iteration complexity $\widetilde{O}(d/\varepsilon)$ with exact scores against the polynomial dependence of [[chendaras2023restoration]] and the $\widetilde{O}(d^2/\varepsilon)$ of a recent Runge-Kutta analysis (Huang et al., 2024) (Section 3.2).