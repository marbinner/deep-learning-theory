---
type: result
kind: proposition
summary: As the layer imbalance vanishes, the Bregman divergence from a nonzero pretrained predictor divided by half the log inverse imbalance converges to a penalty set by the signed support of the predictor and not its magnitudes.
rigor: proved
provenance: published
source: "[[decleves2026statistical]]"
locator: "Section 3.2, Eqs. (3) and (4); Proposition 2, Section 4.1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Pretrained predictor with vanishing layer imbalance]]"]
independent-of: [data, target, objective, algorithm, regime]
shows: ["[[Implicit bias]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Fix coefficient vectors $\beta, \beta^0 \in \mathbb{R}^d$ and let $\psi_\mu$ be the [[Hyperbolic entropy|hyperbolic entropy]] whose scale is $2\mu$ in every coordinate, for the layer imbalance $\mu > 0$ of [[Pretrained predictor with vanishing layer imbalance]], and $G_{\psi_\mu}(\beta, \beta^0) := \psi_\mu(\beta) - \psi_\mu(\beta^0) - \langle \nabla \psi_\mu(\beta^0), \beta - \beta^0 \rangle$ its Bregman divergence. Set $\alpha_\mu := \frac{1}{2}\log(1/\mu)$ and let $\mathcal{S}_{\mathrm{init}} := \operatorname{supp}(\beta^0)$. Then as $\mu \to 0$,

$$\frac{G_{\psi_\mu}(\beta, \beta^0)}{\alpha_\mu} \to \mathcal{J}_{\beta^0}(\beta) := \sum_{j \notin \mathcal{S}_{\mathrm{init}}} |\beta_j| + \sum_{j \in \mathcal{S}_{\mathrm{init}}} \bigl( |\beta_j| - \operatorname{sign}(\beta_j^0) \beta_j \bigr) .$$

> [!notation]
> - $\psi_\mu$ — the hyperbolic entropy of [[Hyperbolic entropy]] at the scale $\delta_j = 2\mu$ for every coordinate $j$.
> - $G$ — the Bregman divergence of the hyperbolic entropy, which [[Hyperbolic entropy]] writes with the letter `D`; $G_{\psi_\mu}$ is the divergence of $\psi_\mu$.
> - $D$ — the depth of the diagonal network, as in [[Diagonal linear network (definition)]].
> - $\alpha$ — half the logarithm of the inverse layer imbalance; $\alpha_\mu$ is its value at imbalance $\mu$.
> - $\mathcal{S}$ — a support; $\mathcal{S}_{\mathrm{init}}$ is the support of the pretrained predictor $\beta^0$, the set of inherited coordinates.
> - $\mathcal{J}$ — the leading penalty; $\mathcal{J}_{\beta^0}(\beta)$ is its value at $\beta$ for pretrained predictor $\beta^0$, a sum over coordinates.
> - $\operatorname{supp}$ — the support of a vector: the set of coordinates where it is nonzero.
> - $\operatorname{sign}$ — the sign function: $1$ for positive arguments, $-1$ for negative arguments and $0$ at zero.

```quote
$$\frac{\mathrm{d}}{\mathrm{d}t}\nabla\phi_{\mu}(\beta^{\mu}(t))=-\nabla L(\beta^{\mu}(t)),\quad\text{where}\quad\phi_{\mu}(\beta)\coloneqq\frac{1}{2}\sum_{i=1}^{d}\Big[\beta_{i}\operatorname{arcsinh}\!\Big(\frac{\beta_{i}}{\mu}\Big)-\sqrt{\beta_{i}^{2}+\mu^{2}}\Big]$$
(3)
is the hyperbolic entropy (Ghai et al., 2020). [...] where $D_{\phi_{\mu}}(\beta,\beta^{0})\coloneqq\phi_{\mu}(\beta)-\phi_{\mu}(\beta^{0})-\langle\nabla\phi_{\mu}(\beta^{0}),\beta-\beta^{0}\rangle$ is the associated Bregman divergence. [...]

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
- The source's potential, its Eq. (3), has one scale $\mu$ for all coordinates. Putting $\delta_j = 2\mu$ into the function of [[Hyperbolic entropy]] gives the source's potential plus the constant $d\mu/2$, and a constant does not change the Bregman divergence: the divergence of the proposition is the one of that definition at scale $2\mu$.
