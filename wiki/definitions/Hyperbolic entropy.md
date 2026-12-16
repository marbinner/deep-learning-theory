---
type: definition
kind: object
aliases: [Hyperbolic entropy potential]
summary: The convex potential of the mirror flow of a two-layer diagonal linear network, whose Bregman divergence from the initialization selects the fine-tuning interpolant.
source: "[[decleves2026statistical]]"
locator: "Section 3.2, Eq. (3)"
assumes: ["[[Pretrained predictor with vanishing layer imbalance]]"]
review: draft
---

For the layer imbalance parameter $\mu > 0$ of [[Pretrained predictor with vanishing layer imbalance]] and a vector $\beta \in \mathbb{R}^d$, the **hyperbolic entropy** is

$$\psi_\mu(\beta) = \frac{1}{2} \sum_{j=1}^{d} \left[ \beta_j \operatorname{arcsinh}\!\left(\frac{\beta_j}{\mu}\right) - \sqrt{\beta_j^2 + \mu^2} \right] .$$

Its Bregman divergence from a reference vector $\beta^0 \in \mathbb{R}^d$ is

$$G_{\psi_\mu}(\beta, \beta^0) := \psi_\mu(\beta) - \psi_\mu(\beta^0) - \langle \nabla \psi_\mu(\beta^0), \beta - \beta^0 \rangle .$$

> [!notation]
> - $\psi$ — the hyperbolic entropy potential; $\psi_\mu$ is its value at layer imbalance $\mu$.
> - $G$ — the Bregman divergence of the hyperbolic entropy; $G_{\psi_\mu}$ is its value from a reference predictor.
> - $\operatorname{arcsinh}$ — the inverse hyperbolic sine.

```quote
$$\frac{\mathrm{d}}{\mathrm{d}t}\nabla\phi_{\mu}(\beta^{\mu}(t))=-\nabla L(\beta^{\mu}(t)),\quad\text{where}\quad\phi_{\mu}(\beta)\coloneqq\frac{1}{2}\sum_{i=1}^{d}\Big[\beta_{i}\operatorname{arcsinh}\!\Big(\frac{\beta_{i}}{\mu}\Big)-\sqrt{\beta_{i}^{2}+\mu^{2}}\Big]$$
(3)
is the hyperbolic entropy (Ghai et al., 2020). The mirror flow structure provides a direct characterization of the implicit bias of gradient flow and makes the role of initialization explicit. If the flow converges to an interpolator $\beta_{\infty}^{\mu}$, the mirror identity implies
$$\beta_{\infty}^{\mu}=\argmin_{\beta\in\mathbb{R}^{d}:\mathbf{X}\beta=\mathbf{y}}D_{\phi_{\mu}}(\beta,\beta^{0}),$$
(4)
where $D_{\phi_{\mu}}(\beta,\beta^{0})\coloneqq\phi_{\mu}(\beta)-\phi_{\mu}(\beta^{0})-\langle\nabla\phi_{\mu}(\beta^{0}),\beta-\beta^{0}\rangle$ is the associated Bregman divergence.
Thus initialization affects the selected interpolator through the reference point of the divergence.
```

## Remarks

- The source writes the potential as `\phi_{\mu}` and the divergence as `D_{\phi_{\mu}}`, and indexes coordinates by $i$; this note uses $\psi_\mu$ and $G_{\psi_\mu}$ because the wiki reserves $\varphi$ for an activation function and $D$ for the depth of a diagonal network, and it uses the coordinate index $j$ of [[Notation for data and models]].
- The source's mirror identity says that if gradient flow converges to an interpolator, that interpolator minimizes the Bregman divergence from the initialization $\beta^0$ among all interpolants.
