---
type: result
summary: For every score-estimation error level there is a compactly supported two-interval mixture and estimates within that error, and a large enough guidance freezes the guided ODE outside the support of the data with probability close to one.
rigor: proved
kind: theorem
provenance: published
source: "[[chidambaram2024what]]"
locator: "Theorem 6 (stated as Theorem 3)"
assumes: ["[[One-dimensional two-component mixture on disjoint intervals with bounded density ratio]]", "[[Classifier-free guidance of a diffusion flow with exact scores]]", "[[Standard Gaussian initial state of the guided ODE]]"]
independent-of: [target, architecture, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Classifier-free guidance]]"]
review: draft
---

For every error level $\varepsilon\in(0,1)$ there is a one-dimensional mixture of two densities supported on disjoint intervals $[\alpha_1,\alpha_2]$ and $[-\alpha_2,-\alpha_1]$ that satisfy [[One-dimensional two-component mixture on disjoint intervals with bounded density ratio|the bounded density-ratio condition]], and a guidance strength $\gamma$ larger than $\widetilde{\Omega}\bigl(\sqrt{\log\log(1/\varepsilon)}\bigr)$, with a sufficiently large hidden constant, and estimates $s^{(1)}_\tau$ and $s_\tau$ of the conditional and unconditional scores at every diffusion time $\tau$ whose squared $L^2$ error under the corresponding noised densities is at most $\varepsilon$, such that the following holds. Run the [[Probability flow ODE|probability flow ODE]] under [[Classifier-free guidance of a diffusion flow with exact scores|exact-score classifier-free guidance]] of strength $\gamma$, starting from the [[Standard Gaussian initial state of the guided ODE|standard Gaussian]], with the true scores replaced by these estimates. Then with probability at least $1-\exp(-\gamma/8)$ the resulting sample lies outside the support of the data distribution; with this probability it is exactly equal to $\log(\gamma)/32$.

Any nonzero score-estimation error, however small, is pushed off the support by a guidance strength large enough. The trajectory that leaves the support freezes at the point $\log(\gamma)/32$: inside the interval $[\log(\gamma)/32,\infty)$ the guided field built from the constructed estimates vanishes.

```quote
Given $0<\epsilon<1$, assume $w\geq\widetilde{\Omega}(\sqrt{\log\log(1/\epsilon)})$, where the hidden constant factor is sufficiently large. There exist densities $p^{(1)},p^{(-1)}$ satisfying Assumption 1, as well as functions $s^{(1)}_{t},s_{t}$ satisfying

$$\left\lVert\nabla\log p^{(1)}_{t}+s^{(1)}_{t}\right\rVert^{2}_{L_{2}(p^{(1)}_{t})}\leq\epsilon\qquad\text{and}\qquad\left\lVert\nabla\log p_{t}+s_{t}\right\rVert^{2}_{L_{2}(p_{t})}\leq\epsilon$$ (46)

such that, if one runs the guided ODE with guidance parameter $w$ but with $\nabla\log p^{(1)}_{t}$ and $\nabla\log p_{t}$ replaced by $s^{(1)}_{t}$ and $s_{t}$ respectively, then with probability at least $1-e^{-w/8}$, the resulting sample lies outside of the domain of $p$. In fact, with this probability, the sample will be exactly equal to $\ln(w)/32$.
```

> [!notation]
> - $\gamma$ — the guidance strength; the source writes `$w$`.
> - $\varepsilon$ — the bound on the squared $L^2$ error of the score estimates; the source writes `$\epsilon$`.
> - $s_\tau$ — the estimate of the unconditional score at diffusion time $\tau$; $s^{(1)}_\tau$ is the estimate of the conditional score at the same time.
> - $\tau$ — the diffusion time. The source writes `$t$`.
> - $\alpha_1$ — the inner edge of the support intervals of the mixture components.
> - $\alpha_2$ — the outer edge of the support intervals of the mixture components; see $\alpha_1$.

## Proof

The source proves Theorem 6 in Section 5: with $p^{(1)}$ and $p^{(-1)}$ uniform on $[1,2]$ and $[-2,-1]$, it constructs scores that agree with the true ones up to $L^2$ error $\varepsilon$ and shows that the guided ODE started in the high-probability region swings past the edge of the support and never returns.

## Remarks

- The source states the same construction as Theorem 3 in its introduction and adds that the phenomenon is not one of numerical precision: it applies even when the guided ODE is run with infinite precision ([[chidambaram2024what]], Section 1).
- The guidance strength needed grows like $\sqrt{\log\log(1/\varepsilon)}$ as $\varepsilon$ tends to zero, so an arbitrarily accurate score does not exempt a sufficiently large guidance; and the estimate must hold in $L^2$ under the noised densities, not pointwise.
- The result motivates the source's rule of thumb for choosing $w$: take the largest guidance for which the trajectory does not swing away from the support and return ([[chidambaram2024what]], Section 1; Section 6).