---
type: result
summary: For a two-layer ReLU network trained by gradient flow on samples drawn i.i.d. from a distribution, in the condensed region of its phase diagram the relative change of the input weights is much greater than one for sufficiently large width.
rigor: proved
kind: theorem
provenance: published
source: "[[luo2021phase]]"
locator: "Theorem 8"
assumes: ["[[Gradient flow (definition)]]", "[[Small initialization of the weights]]"]
independent-of: ["target", "objective"]
shows: ["[[Condensation of hidden weights]]"]
uses: ["[[Condensation of hidden weights]]"]
models: ["[[Two-layer network]]"]
architectures: []
review: draft
---

Consider a two-layer ReLU network of width $m$ trained by [[Gradient flow (definition)|gradient flow]] on the mean squared error, on samples $\{(x_i,y_i)\}_{i=1}^n$ drawn i.i.d. from some distribution, with the input weights initialized at a scale that makes the network leave its linearization as the width grows. Let $\mathrm{RD}(\theta_w(t)) = \lVert\theta_w(t)-\theta_w(0)\rVert / \lVert\theta_w(0)\rVert$ be the relative change of the input weights during the run, and let $\gamma$ and $\gamma'$ be the two coordinates of the phase diagram, the scaling exponents of the input and output weight scales in $m$, taken as the limits $\gamma=\lim_{m\to\infty}-\log\kappa/\log m$ and $\gamma'=\lim_{m\to\infty}-\log\kappa'/\log m$. In the region of the phase diagram with $\gamma>1$ and $\gamma'<\gamma-1$, for sufficiently large $m$ the relative change of the input weights is much greater than one, with high probability over the initialization:

$$\sup_{t\in[0,\infty)} \mathrm{RD}(\theta_w(t)) \gg 1 .$$

The input weights move far from their initialization: this is the **condensed regime** of the phase diagram. The source's Theorem 8 proves only that the relative change is much greater than one; that the active neurons concentrate at a few discrete orientations — [[Condensation of hidden weights]] — is demonstrated by the source's experiments, not proved (Section 4.2).

```quote
#### Theorem 8 (condensed regime) .

The sample set $S={\{(\bm{x}_{i},y_{i})\}}_{i=1}^{n}\subset\Omega$ with $\bm{x}_{i}$'s drawn i.i.d. from some unknown distribution $\mathcal{D}$. Suppose that Assumption 2 and Assumption 3 hold. Suppose that $\gamma>1$ and $\gamma^{\prime}<\gamma-1$ and the dynamics (26)–(29) is considered. Then for sufficiently large $m$, with probability at least $1-2\exp\left(-\frac{C_{0}m(d+1)}{4C_{\psi,1}^{2}}\right)$ over the choice of $\bm{\theta}^{0}$, we have

$$\sup\limits_{t\in[0,+\infty)}\mathrm{RD}(\bm{\theta}_{\bm{w}}(t))=\sup\limits_{t\in[0,+\infty)}\frac{\lVert\bm{\theta}_{\bm{w}}(t)-\bm{\theta}_{\bm{w}}^{0}\rVert_{2}}{\lVert\bm{\theta}_{\bm{w}}^{0}\rVert_{2}}\gg 1.$$
```

> [!notation]
> - $\mathrm{RD}$ — the relative change of the input weights: $\mathrm{RD}(\theta_w(t)) = \lVert\theta_w(t)-\theta_w(0)\rVert / \lVert\theta_w(0)\rVert$.
> - $\gamma$ — the first coordinate of the phase diagram, the limit $\lim_{m\to\infty}-\log\kappa/\log m$ of the scaling exponent of the input weight scale in the width; $\gamma'$ is the second, the limit of the scaling exponent of the output weight scale.
> - $C_0$ — a positive constant of the source, bounding the probability of the event.
> - $\kappa$ — the energetic scaling parameter of the source, $\kappa=\beta_1\beta_2/\alpha$, the scale of the network output in the width; $\kappa'=\beta_1/\beta_2$ is the dynamical scaling parameter of the output weights.
> - $\beta_1$ — the scale of the initialization of the output weights of the source.
> - $\beta_2$ — the scale of the initialization of the input weights of the source.
> - $\alpha$ — the scaling factor of the gradient flow of the source.
> - $\delta$ — a small positive number, the probability with which the source's Assumption 3 holds for large $m$.

## Proof

In the source, Theorem 8 is proved in Section 5 and Appendix C, by a neuron-wise estimate that bounds the output weight of each unit by the norm of its input weight plus its initial value, which controls the growth of the input weights. Its informal statement is Theorem 2*, which the source writes as $\lim_{m\to\infty}\sup_t \mathrm{RD}(\theta_w(t)) = +\infty$.

## Remarks

- The theorem proves that the input weights move far from their initialization in the condensed regime; the **condensation** itself — that the active neurons concentrate at discrete orientations — is demonstrated experimentally in the source (Section 4.2), not proved. The source leaves the mechanism of condensation and its implicit regularization open (Section 6).
- The coordinates $\gamma$ and $\gamma'$ fix the initialization and the output scale; the phase diagram separates the linear regime ($\sup_t\mathrm{RD}\to 0$, proved as Theorem 6), the critical regime ($\sup_t\mathrm{RD}\to O(1)$, with the [[Mean-field limit]] one point in it) and the condensed regime ($\sup_t\mathrm{RD}\gg 1$).
- The result is in the infinite-width limit, which the source takes as its starting point because the regimes cannot be sharply identified at finite width; the experiments compare widths $m=10^3,10^4,10^6$ and find the condensation strengthening with $m$. The informal statement Theorem 2* phrases the divergence as the limit $\sup_t\mathrm{RD}\to+\infty$ as $m\to\infty$; Theorem 8 itself states the conclusion for sufficiently large $m$.
- The theorem's hypotheses include the source's Assumption 2 (the scaling limits $\gamma,\gamma'$ exist) and Assumption 3 (the labels satisfy $\max_i y_i\ge 1/2$, and the network is trained to empirical risk at most $1/(32n)$); the source notes that Assumption 3 holds with probability at least $1-\delta$ for large $m$ under its Assumptions 1 and 2 (Remark 28).
- The source writes the input weights as `\bm{\theta}_{\bm{w}}` and the activation as `\sigma`; this wiki writes the weights as $\theta_w$ and the activation as $\varphi$ ([[Notation]]).