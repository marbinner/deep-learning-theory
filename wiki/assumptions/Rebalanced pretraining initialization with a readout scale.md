---
type: assumption
aliases: [Rebalanced pretraining initialization]
summary: Pretraining starts from balanced positive and negative pathways with absolute and relative scales, and fine-tuning rebalances them to a zero predictor and resets the readout to a fixed scale.
axis: initialization
source: "[[anguita2026theory]]"
locator: "Section 3.2, Eqs. (2)-(5)"
models: ["[[Diagonal linear network]]"]
review: draft
---

A two-layer [[Diagonal linear network (definition)|diagonal linear network]] has hidden weights $w^+_{\mathrm{PT}}, w^-_{\mathrm{PT}} \in \mathbb{R}^d$, readout weights $v^+_{\mathrm{PT}}, v^-_{\mathrm{PT}} \in \mathbb{R}^d$, and predicts from the coefficient vector $v^+ \circ w^+ - v^- \circ w^-$, where $\circ$ is the entrywise product. At the start of pretraining the positive and negative pathways are balanced within each layer, $w^+_{\mathrm{PT}}(0) = w^-_{\mathrm{PT}}(0)$ and $v^+_{\mathrm{PT}}(0) = v^-_{\mathrm{PT}}(0)$. For every coordinate $j \in [d]$, the absolute and relative scales of that initialization are

$$c_{\mathrm{PT},j} := w^+_{\mathrm{PT},j}(0) w^-_{\mathrm{PT},j}(0) + v^+_{\mathrm{PT},j}(0) v^-_{\mathrm{PT},j}(0), \qquad \kappa_{\mathrm{PT},j} := \frac{w^+_{\mathrm{PT},j}(0) w^-_{\mathrm{PT},j}(0) - v^+_{\mathrm{PT},j}(0) v^-_{\mathrm{PT},j}(0)}{c_{\mathrm{PT},j}} \in [-1, 1] .$$

After pretraining, fine-tuning rebalances the paths by setting $w^\pm_{\mathrm{FT}}(0) := w^+_{\mathrm{PT}}(\infty) + w^-_{\mathrm{PT}}(\infty)$ for both signs, so that the network function is zero at the start of fine-tuning, and reinitializes the readout to a fixed scale, $v^\pm_{\mathrm{FT}}(0) := \gamma_{\mathrm{FT}} \ge 0$.

> [!notation]
> - $v$ — the readout weight vector of the diagonal linear network, with positive and negative pathways before pretraining and after reinitialization in fine-tuning.
> - $c$ — the coordinatewise absolute initialization scale of pretraining; $c_{\mathrm{PT},j}$ is its value at coordinate $j$.
> - $\kappa$ — the coordinatewise relative initialization scale between the layers; $\kappa_{\mathrm{PT},j}$ is its value at coordinate $j$ during pretraining.
> - $\gamma$ — the readout reinitialization scale; $\gamma_{\mathrm{FT}}$ is its value.

```quote
Initialization. We assume $w^{+}(0)=w^{-}(0)$ and $v^{+}(0)=v^{-}(0)$ (to avoid biasing the network towards positive or negative coefficients). Building on insights from the feature learning literature, we focus on two key aspects of the weight initialization: 1) the absolute scale (capturing the overall initial weight magnitude),
$$c_{PT}:=\mathbf{w}_{PT}^{+}(0)\mathbf{w}_{PT}^{-}(0)+\mathbf{v}_{PT}^{+}(0)\mathbf{v}_{PT}^{-}(0),$$
(2)
and 2) the relative scale (capturing the difference in initial weight magnitude between the first and the second layer),
$$\lambda_{PT}:=\frac{\mathbf{w}_{PT}^{+}(0)\mathbf{w}_{PT}^{-}(0)-\mathbf{v}_{PT}^{+}(0)\mathbf{v}_{PT}^{-}(0)}{c_{PT}}\in[-1,1].$$
(3)
After pretraining, we re-balance the positive and negative pathways by setting
$$\mathbf{w}_{FT}^{\pm}(0):=\mathbf{w}_{PT}^{+}(\infty)+\mathbf{w}_{PT}^{-}(\infty),$$
(4)
to ensure that the effective network function at the beginning of fine-tuning is zero again: $\beta_{FT}(0)=0$. [...]
We re-initialize the readout weights to a fixed scale $\gamma_{FT}$:
$$\mathbf{v}_{FT}^{\pm}(0):=\gamma_{FT}\geq 0.$$
(5)
```

## Remarks

- The source defines the scales coordinatewise; Appendix B.1 writes `c_{PT,i}` and `\lambda_{PT,i}` for coordinate $i$ ([[anguita2026theory]], line 1060). This note writes $d$ for the source's input dimension and indexes coordinates by $j$. The two scales are conserved during pretraining.
- The source writes the relative scale as `\lambda_{PT}`; this note writes $\kappa_{\mathrm{PT}}$ because the wiki reserves $\lambda$ for a penalty.
- Rebalancing is specific to the diagonal linear network: without it, the sign of each pathway would act as an additional inductive bias towards pretrained signs. The source says this would obscure the effect of feature overlap.
