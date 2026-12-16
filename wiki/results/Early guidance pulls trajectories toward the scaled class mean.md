---
type: result
summary: In a Gaussian-mixture conditional with one shared isotropic variance, guidance brings early reverse trajectories in expectation closer to the guidance-scaled class-weighted mean than the unguided conditional trajectory.
rigor: proved
kind: theorem
provenance: published
source: "[[jin2025stagewise]]"
locator: "Theorem 3.2"
assumes: ["[[Standard Gaussian unconditional distribution]]", "[[Conditional Gaussian mixture with one shared isotropic variance]]", "[[Linear-decay Gaussian forward process]]", "[[Classifier-free guidance of a diffusion flow with exact scores]]", "[[Same Gaussian initialization for both guided and unguided flows]]"]
independent-of: [target, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Effect of guidance on diversity]]"]
review: draft
---

Under [[Conditional Gaussian mixture with one shared isotropic variance|a conditional Gaussian mixture with one shared isotropic variance]] and [[Standard Gaussian unconditional distribution|standard Gaussian unconditional distribution]], let $\bar\mu=\sum_{k=1}^{M}\rho_k\mu_k$ be the class-weighted mean and let the guided and conditional probability-flow trajectories start from the [[Same Gaussian initialization for both guided and unguided flows|same Gaussian initial point]] $u_1\sim\mathcal{N}(0,I_d)$, with [[Linear-decay Gaussian forward process|linear-decay Gaussian noise]] and [[Classifier-free guidance of a diffusion flow with exact scores|exact-score classifier-free guidance]] of strength $\gamma$. Then for every $\gamma>1$ there is a time $\tau_0<1$ such that for all $\tau\in[\tau_0,1)$,

$$\mathbb{E}\bigl\lVert u_\tau^{\text{guided}}-\gamma\bar\mu\bigr\rVert_2^2 < \mathbb{E}\bigl\lVert u_\tau^{\text{cond}}-\gamma\bar\mu\bigr\rVert_2^2.$$

In expectation the guided trajectory is closer to the scaled class mean $\gamma\bar\mu$ than the conditional trajectory early in reverse sampling.

```quote
Let $\bar{\bm{\mu}}=\sum_{k=1}^{K}\pi_{k}{\bm{\mu}}_{k}$ denote the class-weighted mean of the Gaussian mixture prior, and assume the same initialization ${\bm{x}}_{1}\sim\mathcal{N}(\mathbf{0},{\mathbf{I}})$ for both trajectories.
Then for any $\omega>1$, there exists a time point $t_{e1}<1$ such that, for all $t\in[t_{e1},1)$,

$$\mathbb{E}\!\left[\bigl\|{\bm{x}}_{t}^{(\textsc{CFG})}-\omega\bar{\bm{\mu}}\bigr\|_{2}^{2}\right]<\mathbb{E}\!\left[\bigl\|{\bm{x}}_{t}^{(y)}-\omega\bar{\bm{\mu}}\bigr\|_{2}^{2}\right],$$

where $\omega$ is the guidance weight, ${\bm{x}}_{t}^{(y)}$ is the solution to the conditional probability flow ODE and ${\bm{x}}_{t}^{(\textsc{CFG})}$ the solution to the CFG-driven ODE, both starting from ${\bm{x}}_{1}$.
In expectation, the CFG-driven trajectory remains closer to the reference point $\omega\bar{\bm{\mu}}$ than the purely conditional one in the early stage of sampling.
```

> [!notation]
> - $u$ — a state of a reverse probability-flow trajectory at diffusion time $\tau$; $u_\tau^{\text{guided}}$ is the guided trajectory and $u_\tau^{\text{cond}}$ the unguided conditional one. The source writes `$x_t^{(\text{CFG})}$` and `$x_t^{(y)}$`.
> - $\tau$ — the diffusion time, with data at $0$ and the Gaussian prior at $1$. The source writes `$t$`.
> - $\gamma$ — the classifier-free guidance strength; the source writes `$\omega$`.
> - $M$ — the number of Gaussian components in the conditional mixture.
> - $\rho_k$ — the weight of component $k$.
> - $\mu_k$ — the mean of component $k$; $\bar\mu$ is the class-weighted mean of the component means.

## Proof

The source proves Theorem 3.2 in Appendix C.1.

## Remarks

The source interprets this early closeness to $\gamma\bar\mu$ as the source of an initialization bias that makes weaker modes harder to reach later in sampling, and combines it with the persistence result [[The weaker mode of an equal-variance Gaussian mixture keeps a guidance-independent basin]]. The statement concerns an expectation over the shared initial noise and not the mass of any individual mode.

