---
type: definition
kind: quantity
aliases: [Inverse relative scale of the model]
summary: "The quantity the source compares with one to tell whether training stays in the linearization: the distance from the initial output to the target, times the norm of the second differential over the square of the norm of the differential."
source: "[[chizat2019lazy]]"
locator: "Section 1.2, Eq. (1)"
review: draft
---

For a model $h$ with parameters $\theta$, initialized at $\theta_0$ and a target $y^\star$, the **inverse relative scale** of $h$ at $\theta_0$ is

$$\kappa_h(\theta_0) = \lVert h(\theta_0) - y^\star \rVert \, \frac{\lVert \mathrm{H}h(\theta_0) \rVert}{\lVert \mathrm{J}h(\theta_0) \rVert^2} ,$$

where $\mathrm{J}h$ is the differential of $h$ with respect to its parameters and $\mathrm{H}h$ its second differential. The source derives it as a sufficient condition for [[Lazy training]]: for the [[Squared loss]], training stays close to the linearization when $\kappa_h(\theta_0) \ll 1$ (Eq. (1) of the source). It is a quantity at the initialization, not a property of the trained path; the source notes that lazy training could occur even when it is large, the criterion being sufficient only.

> [!notation]
> - $h$ — the model: a map from the parameters to the output that the loss is applied to.
> - $\kappa_h$ — the inverse relative scale of the model $h$ at its initialization.
> - $y^\star$ — the target that the square loss compares the output with.
> - $\mathrm{J}$ — the differential of the model with respect to its parameters, written $\mathrm{J}h$; the source writes `Dh` for it.
> - $\mathrm{H}$ — the second differential of the model with respect to its parameters, written $\mathrm{H}h$; the source writes `D^2h` for it.
> - $F$ — the training objective: the loss applied to the output of the model, $F(\theta) = \Phi(h(\theta))$ for a loss $\Phi$.
> - $\Phi$ — the loss, a function of the output of the model; the source writes `R` for it.
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.

```quote
For the square loss $R(y)=\frac{1}{2}\|y-y^{\star}\|^{2}$ for some $y^{\star}\in\mathcal{F}$, this leads to the simpler criterion

$\displaystyle\kappa_{h}(w_{0})\coloneqq\|h(w_{0})-y^{\star}\|\frac{\|D^{2}h(w_{0})\|}{\|Dh(w_{0})\|^{2}}\ll 1,$

(1)

using the approximation $\|\nabla F(w_{0})\|=\|Dh(w_{0})^{\intercal}(h(w_{0})-y^{\star})\|\approx\|Dh(w_{0})\|\cdot\|h(w_{0})-y^{\star}\|$. This quantity $\kappa_{h}(w_{0})$ could be called the inverse relative scale of the model $h$ at $w_{0}$.
```

## Remarks

- The general criterion behind Eq. (1) is that the relative change of the loss during one gradient step be much larger than the relative change of the differential of $h$ ([[Lazy training]], Section 1.2); for the square loss it reduces to $\lVert \nabla F(\theta_0) \rVert / F(\theta_0) \gg \lVert \mathrm{H}h(\theta_0) \rVert / \lVert \mathrm{J}h(\theta_0) \rVert$.
- The source proves in [[Scaling the output of a model with a square loss stays close to its linearization]] that this quantity indeed controls how much the training dynamics differs from the linearized dynamics for the square loss (Section 1.2).
- For a model whose output is multiplied by a scale $\alpha$, the criterion becomes $\kappa_{\alpha h}(\theta_0) = \alpha^{-1} \lVert \alpha h(\theta_0) - y^\star \rVert \, \lVert \mathrm{H}h(\theta_0) \rVert / \lVert \mathrm{J}h(\theta_0) \rVert^2$ ([[Large output scale]], Section 1.2), which is why a large output scale makes it small when the initial output has bounded norm.
- The source writes the differential as `Dh` and the second differential as `D^2h`; this wiki writes them $\mathrm{J}h$ and $\mathrm{H}h$.