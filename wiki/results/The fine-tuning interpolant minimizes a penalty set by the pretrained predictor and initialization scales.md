---
type: result
kind: theorem
summary: Pretraining then fine-tuning by gradient flow on a two-layer diagonal linear network selects the interpolant minimizing a separable penalty whose coordinate scales depend on the pretrained predictor and both initialization scales.
rigor: proved
provenance: published
source: "[[anguita2026theory]]"
locator: "Theorem 4.1, Section 4.1, Eqs. (11)-(14)"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Convergence to a global minimum that fits the data]]", "[[Rebalanced pretraining initialization with a readout scale]]"]
independent-of: [data, target, regime]
shows: ["[[Implicit bias]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Train a [[Diagonal linear network (definition)|diagonal linear network]] by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss]] first on the pretraining data $(X_{\mathrm{PT}}, y_{\mathrm{PT}}) \in \mathbb{R}^{n_{\mathrm{PT}} \times d} \times \mathbb{R}^{n_{\mathrm{PT}}}$ and then on the fine-tuning data $(X_{\mathrm{FT}}, y_{\mathrm{FT}}) \in \mathbb{R}^{n_{\mathrm{FT}} \times d} \times \mathbb{R}^{n_{\mathrm{FT}}}$, with the rebalanced initialization and readout scale of [[Rebalanced pretraining initialization with a readout scale]]. Suppose that both stages converge to zero training error. Then the predictor $\hat\beta_{\mathrm{FT}}$ reached after fine-tuning minimizes
$$Q_\nu(\hat\beta_{\mathrm{FT}}) = \sum_{j=1}^{d} q_{\nu_j}(\hat\beta_{\mathrm{FT},j}) \qquad \text{subject to} \qquad X_{\mathrm{FT}}\hat\beta_{\mathrm{FT}} = y_{\mathrm{FT}},$$
where
$$q_\nu(z) = \frac{\sqrt{\nu}}{4}\left(1 - \sqrt{1 + \frac{4z^2}{\nu}} + \frac{2z}{\sqrt{\nu}} \operatorname{arcsinh}\!\left(\frac{2z}{\sqrt{\nu}}\right)\right)$$
and
$$\nu_j = \left( 2c_{\mathrm{PT},j}(1+\kappa_{\mathrm{PT},j})\left(1 + \sqrt{1 + \left(\frac{\hat\beta_{\mathrm{PT},j}}{c_{\mathrm{PT},j}}\right)^2}\right) + \gamma_{\mathrm{FT}}^2 \right)^2 .$$
Here $\hat\beta_{\mathrm{PT}}$ is the predictor reached after pretraining, and $c_{\mathrm{PT},j}$, $\kappa_{\mathrm{PT},j}$, $\gamma_{\mathrm{FT}}$ are the coordinatewise scales of [[Rebalanced pretraining initialization with a readout scale]].

> [!notation]
> - $\hat\beta$ — the predictor reached by training; $\hat\beta_{\mathrm{PT}}$ is its value after pretraining and $\hat\beta_{\mathrm{FT}}$ after fine-tuning, with coordinate $\hat\beta_{\mathrm{PT},j}$ or $\hat\beta_{\mathrm{FT},j}$.
> - $Q$ — the penalty on the fine-tuned predictor, a sum over coordinates.
> - $q$ — the coordinate function of the penalty; $q_\nu$ is its value for scale $\nu$ and $q_{\nu_j}$ at coordinate $j$.
> - $\nu$ — the scale of a coordinate of the penalty; $\nu_j$ is the scale of coordinate $j$, which depends on the pretrained predictor and the initialization scales.
> - $z$ — the argument of the coordinate function $q_\nu$.
> - $\operatorname{arcsinh}$ — the inverse hyperbolic sine.

```quote
#### Theorem 4.1 (Implicit bias) .

Consider a diagonal linear network trained on PT+FT (as described in Section 3.2). Then, the gradient flow solution at convergence is given by

$\displaystyle\arg\min_{\beta_{FT}}Q_{k}(\beta_{FT})\quad\text{s.t.}\,\mathbf{X}_{FT}^{\top}\beta_{FT}=\mathbf{y}_{FT},$

(11)

$\displaystyle\text{where}\quad Q_{k}(\beta_{FT})=\sum_{d=1}^{D}q_{k_{d}}(\beta_{FT,d}),$

(12)

$\displaystyle q_{k}(z)\;=\;\frac{\sqrt{k}}{4}\left(1-\sqrt{1+\frac{4z^{2}}{k}}+\frac{2z}{\sqrt{k}}\operatorname{arcsinh}\left(\frac{2z}{\sqrt{k}}\right)\right),$

(13)

$\displaystyle k_{d}=\Big(2c_{PT}(1+\lambda_{\text{PT}})\Bigl(1+\sqrt{1+(\hat{\beta}_{\text{PT, d}}/c_{\text{PT}})^{2}}\Bigr)\;+\;\gamma^{2}\Big)^{2}.$

(14)
```

## Proof

In [[anguita2026theory]], Appendix B.1 proves the theorem by using the conserved scales $c_{\mathrm{PT}}$ and $\kappa_{\mathrm{PT}}$ to recover the individual-layer weights after pretraining from the effective pretrained predictor, and then matching the Karush–Kuhn–Tucker conditions of the penalty along the fine-tuning gradient flow.

## Remarks

- The extracted text of the source prints the constraint of Eq. (11) with a transpose, `\mathbf{X}_{FT}^{\top}\beta_{FT}=\mathbf{y}_{FT}`; with $X_{\mathrm{FT}} \in \mathbb{R}^{n_{\mathrm{FT}} \times d}$ and $\hat\beta_{\mathrm{FT}} \in \mathbb{R}^d$, the constraint used above is $X_{\mathrm{FT}}\hat\beta_{\mathrm{FT}} = y_{\mathrm{FT}}$. The source also writes $D$ for the input dimension, $d$ for the coordinate index, `k_d` for the coordinate scale and `\lambda_{\mathrm{PT}}` and `\gamma` for the relative and readout scales; its proof in Appendix B.1 (line 1060) writes the scales coordinatewise as `c_{PT,i}` and `\lambda_{PT,i}`. This note uses $d$, $j$, $\nu_j$, $c_{\mathrm{PT},j}$, $\kappa_{\mathrm{PT},j}$ and $\gamma_{\mathrm{FT}}$.
- The penalty depends on the pretrained predictor $\hat\beta_{\mathrm{PT}}$ through the coordinate scales $\nu_j$, and on the relative scale $\kappa_{\mathrm{PT},j}$ even though the relative scale does not change the implicit bias of pretraining itself ([[anguita2026theory]], Section 4.1). The source notes that this extends the earlier special case of [[lippl2024inductive]], which took the pretraining weights infinitesimal with $\kappa_{\mathrm{PT},j} = 0$ and $\gamma_{\mathrm{FT}} = 0$.
- The theorem says which interpolant is selected when both stages reach zero training error; it does not prove that the flows converge to interpolators. The condition [[Convergence to a global minimum that fits the data]] supplies that convergence.
