---
type: result
summary: "At the critical step-size scale of a spiked isotropic mean-field network whose labels are the spike coordinate, one gradient step changes the preactivations by an order-one amount along the spike: the maximal update scale."
rigor: proved
kind: proposition
provenance: published
source: "[[young2026onestep]]"
locator: "Proposition 7"
assumes: ["[[Gaussian inputs with a rank-one spike over an anisotropic bulk]]", "[[Proportional asymptotics]]", "[[Spherical weights, Rademacher readout and mean-field scaling]]", "[[Squared loss]]", "[[Activation continuously differentiable with bounded globally Lipschitz derivative]]"]
models: ["[[Two-layer network]]", "[[Spiked covariance model]]"]
about: ["[[Maximal update parametrization]]"]
review: draft
---

Let the inputs be [[Gaussian inputs with a rank-one spike over an anisotropic bulk]] with the isotropic bulk, $\Sigma_\mathrm{B} = I_d$, and let the labels be the spike coordinate of each input, with the squared loss, in the [[Proportional asymptotics]] regime where $n$, $d$ and $m$ grow together at fixed ratios. Let the first-layer rows be uniform on the unit sphere, the readout the fixed Rademacher one with the mean-field scale, and the training residuals of the squared loss with these labels obey the bound of [[Training residuals of controlled size]], which the source derives inside its proof for this example from the squared loss with the labels equal to the spike coordinate and not as a hypothesis. Let the activation be [[Activation continuously differentiable with bounded globally Lipschitz derivative]] with a non-zero first Hermite coefficient, and the step take a shrinkage factor of order one at the critical step size

$$\eta = \eta_0 \, m \, n^{-2\nu},$$

the scale at which the threshold exponent $\kappa = \frac{1}{2} + \gamma_{\mathrm{sc}} - \delta - 2\nu$ vanishes for this network. Then the change of the weights along the spike direction, normalized by the width, converges in probability:

$$\frac{\lVert (W_1 - W_0) n^{\nu} q \rVert_2}{\sqrt{m}} \to \eta_0 \lvert c_1 \rvert \quad \text{in probability},$$

where $c_1$ is the first Hermite coefficient of the activation. For any scaling with a fixed negative $\kappa$ the same quantity diverges. Because the bulk term of the preactivation change is of order one in probability while this spike term is of at least order one, the root-mean-square change of the preactivations across the $m$ neurons is order one at $\kappa = 0$: this is the [[Maximal update parametrization]] scale, and the bulk term of [[One gradient step on spiked inputs adds a polynomial hierarchy of bounded rank to the feature matrix]] is $o(1)$ entrywise for $\kappa > 0$. Under mean-field scaling the critical step size is $\eta \asymp m n^{-2\nu}$, and under NTK scaling $\eta \asymp m^{1/2} n^{-2\nu}$; with no spike, $\nu = 0$, it is the usual mean-field maximal-update rate $\eta \asymp m$, and a spike of exponent $\nu > 0$ reduces it by the factor $n^{2\nu}$.

```quote
Proposition 7 (Maximal inner-layer update scale). Suppose Assumptions 1, 2, and item (G) of Assumption 4 hold, with $0\leq\nu<1/2$ and $c_{1}^{1}\neq 0$. Consider mean-field normalization $\gamma_{m}=1/m$ and the isotropic bulk model ($\Sigma_{B}=I_{d}$) with squared loss and $y=z$. If $\eta=\eta_{0}mn^{-2\nu}$ for a constant $\eta_{0}>0$ and $\rho=O(1)$, then $$\frac{\|(W_{1}-W_{0})n^{\nu}q\|_{2}}{\sqrt{m}}\longrightarrow_{P}\eta_{0}|c_{1}^{1}|.$$ (10) On the other hand, for any scaling with fixed $\kappa<0$, this quantity diverges. [...] Thus, (10) shows that at $\kappa=0$ the root-mean-square change in preactivations across the $m$ neurons is $\Omega_{P}(1)$, while the bulk term is $O_{P}(1)$ (and for $\kappa<0$ the change diverges). Hence, we get order-one updates and $\mu$P. [...] When $\nu=0$, this recovers the usual mean-field $\mu$P learning rate $\eta\asymp m$. When $\nu>0$, the required step size is reduced by a factor of $n^{2\nu}$.
```

> [!notation]
> - $W_1$ — the first-layer weights after the one gradient step; $W_0$ at initialization; the source writes `W_1`, `W_0`.
> - $q$ — the spike direction of the input covariance, a unit vector; the source writes `q`.
> - $c_1$ — the first Hermite coefficient of the activation; the source writes it `c_1^1`.
> - $\eta_0$ — the constant in front of the critical step size, $\eta_0 > 0$; the source writes it `\eta_0`.
> - $\kappa$ — the threshold exponent of [[One gradient step on spiked inputs adds a polynomial hierarchy of bounded rank to the feature matrix]]; the source writes it `\kappa`.

## Proof

In the source, Appendix C.2: the gradient along the spike direction at initialization, its norm, and the one-step change of the weights along $q$ under the mean-field scaling.

## Remarks

- The source states this as Proposition 7 of [[young2026onestep]], in the discussion of the maximal-update parametrization (Section 3.2). The statement quoted holds its discussion of the root-mean-square change, and the sentence on the step size after it.
- The result is about the boundary of the regime of [[One gradient step on spiked inputs adds a polynomial hierarchy of bounded rank to the feature matrix]]: for $\kappa > 0$ every entry of the feature-matrix change is $o(1)$, which is not the maximal-update parametrization, and for $\kappa < 0$ the change diverges. The scale $\kappa = 0$ is where the change along the spike is of order one.
- The example takes the labels to be the spike coordinate of each input, which aligns the gradient with the spike direction; the source says its discussion holds more generally for any bounded shrinkage factor.
- The source writes the spike direction as `q`, the first Hermite coefficient as `c_1^1` and the step-size constant as `η_0`; this wiki writes $q$, $c_1$ and $\eta_0$.