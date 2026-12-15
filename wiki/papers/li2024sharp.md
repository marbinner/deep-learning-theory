---
type: paper
title: "A Sharp Convergence Theory for The Probability Flow ODEs of Diffusion Models"
authors: [Gen Li, Yuting Wei, Yuejie Chi, Yuxin Chen]
year: 2024
venue: "arXiv preprint"
arxiv: "2408.02320"
summary: "A non-asymptotic total variation bound for the discrete-time probability flow ODE sampler, linear in the dimension and with an explicit score error term, under averaged score and Jacobian error assumptions."
review: draft
---

## What it shows

- For the discrete-time probability flow ODE sampler of Eq. (12), the total variation distance between the sampler's output and the target is bounded by a term of order $d \log^4 T / T$, a term of order $\sqrt{d \log^4 T}\,\varepsilon_{\mathrm{score}}$ and a term of order $d \log^2 T\,\varepsilon_{\mathrm{Jacobi}}$, provided $T \ge C_2 d^2 \log^5 T$ ([[The discrete-time probability flow sampler is close to the data in total variation]]).
- With perfect score estimates, reaching total variation accuracy $\varepsilon$ needs $\widetilde{O}(d/\varepsilon)$ steps for small enough accuracy $\varepsilon$, which the source calls, as far as it knows, the first linear dimension dependence for the probability flow ODE sampler, obtained without smoothness or log-concavity assumptions on the target (Section 3.2).
- The theory holds for any absolutely continuous target whose support lies in a ball of radius $T^{c_R}$ for an arbitrarily large constant $c_R$ (Eq. (20)).
- A two-element example shows that the $\ell_2$ score error assumption alone does not control the total variation distance of the deterministic sampler: a periodic perturbation of the score can make the output discrete and the distance one while the score error is arbitrarily small (Section 3.2), which is why the Jacobian error of Assumption 2 enters.

> [!notation]
> - $T$ — the number of steps of the sampler, which is also the number of steps of the forward chain.
> - $\varepsilon$ — the target accuracy on the total variation distance.
> - $\varepsilon_{\mathrm{score}}$ — the $\ell_2$ score estimation error of Assumption 1, averaged over the steps. The source writes `$\varepsilon_{\mathsf{score}}$`.
> - $\varepsilon_{\mathrm{Jacobi}}$ — the Jacobian estimation error of Assumption 2, averaged over the steps. The source writes `$\varepsilon_{\mathsf{Jacobi}}$`.
> - $c_R$ — the exponent of the support radius: the data lie in a ball of radius $T^{c_R}$ for an arbitrarily large $c_R$.
> - $C_1$, $C_2$ — the universal constants of the bound, unspecified.

## Limits

- The bound needs both an averaged $\ell_2$ score error (Assumption 1) and an averaged Jacobian error (Assumption 2), each averaged over the $T$ steps; the source says its deterministic theory relies on both, while its stochastic theory needs only Assumption 1 (Section 3.1).
- The score estimates are taken as given: the source says nothing about the training that produces them, and disentangles the score learning phase from the data generation phase (Section 3.1).
- The theory is non-asymptotic but its constants are not explicit: $C_1$ and $C_2$ are universal but unspecified, and the bound holds only for $T$ above $C_2 d^2 \log^5 T$.
- The convergence is measured in total variation, and the source's own example shows the total variation distance might not improve as the score error decreases; the source says resorting to other metrics (e.g. the Wasserstein distance) is one potential way to remove the need for Assumption 2 (Section 3.2).