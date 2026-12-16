---
type: result
kind: proposition
summary: As the layer imbalance vanishes, the Bregman divergence from a nonzero pretrained predictor divided by half the log inverse imbalance converges to a penalty set by the signed support of the predictor and not its magnitudes.
rigor: proved
provenance: published
source: "[[decleves2026statistical]]"
locator: "Proposition 2, Section 4.1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Pretrained predictor with vanishing layer imbalance]]"]
independent-of: [data, target, objective, algorithm, regime]
shows: ["[[Implicit bias]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Fix coefficient vectors $\beta, \beta^0 \in \mathbb{R}^d$ and let $\psi_\mu$ be the [[Hyperbolic entropy|hyperbolic entropy]] with Bregman divergence $G_{\psi_\mu}$ for the layer imbalance $\mu > 0$ of [[Pretrained predictor with vanishing layer imbalance]]. Set $\alpha_\mu := \frac{1}{2}\log(1/\mu)$ and let $\mathcal{S}_{\mathrm{init}} := \operatorname{supp}(\beta^0)$. Then as $\mu \to 0$,

$$\frac{G_{\psi_\mu}(\beta, \beta^0)}{\alpha_\mu} \to \mathcal{J}_{\beta^0}(\beta) := \sum_{j \notin \mathcal{S}_{\mathrm{init}}} |\beta_j| + \sum_{j \in \mathcal{S}_{\mathrm{init}}} \bigl( |\beta_j| - \operatorname{sign}(\beta_j^0) \beta_j \bigr) .$$

> [!notation]
> - $\alpha$ — half the logarithm of the inverse layer imbalance; $\alpha_\mu$ is its value at imbalance $\mu$.
> - $\mathcal{S}$ — a support; $\mathcal{S}_{\mathrm{init}}$ is the support of the pretrained predictor $\beta^0$, the set of inherited coordinates.
> - $\mathcal{J}$ — the leading penalty; $\mathcal{J}_{\beta^0}(\beta)$ is its value at $\beta$ for pretrained predictor $\beta^0$, a sum over coordinates.
> - $\operatorname{supp}$ — the support of a vector: the set of coordinates where it is nonzero.
> - $\operatorname{sign}$ — the sign function: $1$ for positive arguments, $-1$ for negative arguments and $0$ at zero.

```quote
#### Proposition 2 (Leading implicit bias) .

For fixed $\beta,\beta^{0}\in\mathbb{R}^{d}$, let $\lambda_{\mu}\coloneqq\frac{1}{2}\log(1/\mu)$. As $\mu\to 0$

$$\textstyle\frac{D_{\phi_{\mu}}(\beta,\beta^{0})}{\lambda_{\mu}}\ {\longrightarrow}\ R_{\beta^{0}}(\beta)\coloneqq\sum_{j\notin S_{\rm init}}|\beta_{j}|+\sum_{i\in S_{\rm init}}\bigl(|\beta_{i}|-\operatorname{sign}(\beta_{i}^{0})\beta_{i}\bigr).$$
```

## Proof

In [[decleves2026statistical]], Section 4.1 and Appendix A derive the limit from the explicit hyperbolic entropy and its Bregman divergence; the source states that the magnitudes of the pretrained coefficients appear only in the second-order correction given in Appendix A.

## Remarks

- On an inherited coordinate, any coefficient preserving the sign of $\beta_j^0$ has zero leading-order cost, while reversing the sign costs $2|\beta_j|$. Outside the pretrained support, the cost is the usual $\ell_1$ cost. The leading penalty therefore depends on the signed support of $\beta^0$, not on the magnitudes of its entries.
- The source contrasts this with [[lippl2024inductive]], where fine-tuning starts from a zero predictor and the penalty is invariant to sign changes of a coordinate.
- The leading penalty does not distinguish true coordinates of the downstream target from false positives inherited from pretraining: both receive the same leading-order treatment ([[decleves2026statistical]], Section 4.1).
- In the source's notation the scale is `\lambda_{\mu}`, the divergence is `D_{\phi_{\mu}}`, the potential is `\phi_{\mu}`, the penalty is `R_{\beta^{0}}` and the inherited support is `S_{\rm init}`; this note writes $\alpha_\mu$, $G_{\psi_\mu}$, $\psi_\mu$, $\mathcal{J}_{\beta^0}$ and $\mathcal{S}_{\mathrm{init}}$.
