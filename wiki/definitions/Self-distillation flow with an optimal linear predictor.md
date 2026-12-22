---
type: definition
kind: procedure
aliases: [Fast-predictor self-distillation flow]
summary: Two encoders follow in continuous time the gradient of their prediction loss with the target view held constant, while the linear predictor is at its ridge regression optimum at every instant.
axis: algorithm
source: "[[arbel2026peira]]"
locator: "Equations (3), (5) and (7)"
uses: ["[[Ridge-regularized symmetric prediction loss]]"]
review: draft
---

Take the [[Ridge-regularized symmetric prediction loss]] $\mathcal{L}_1 + \mathcal{L}_2$ with its penalty on $P$. In the **self-distillation flow with an optimal linear predictor** the predictor is at every time $t$ the minimizer for the present encoders, and each encoder moves against the gradient of the term in which it makes the prediction,

$$\frac{\mathrm{d} U_t}{\mathrm{d}t} = - \nabla_U \mathcal{L}_1(P_t, U_t, V_t), \qquad \frac{\mathrm{d} V_t}{\mathrm{d}t} = - \nabla_V \mathcal{L}_2(P_t, U_t, V_t), \qquad P_t = C_{\mathrm{cross}} \bigl( C_{\mathrm{in}} + \lambda I \bigr)^{-1} \text{ at } (U_t, V_t) .$$

The term in which an encoder is the target gives it no gradient. This is the stop-gradient. For the first encoder the equation reads

$$\frac{\mathrm{d} U_t(x_1)}{\mathrm{d}t} = - P_t^\top \Bigl( P_t\, U_t(x_1) - \mathbb{E}\bigl[ V_t(x_2) \mid x_1 \bigr] \Bigr) - \lambda\, U_t(x_1) .$$

```quote
Following Tang et al. [2023], we consider the fast-predictor regime where the regressor is optimized much faster than the encoders. [...] Specifically, we consider the learning dynamics arising from applying a [...] operation to the teacher views in $\mathcal{P}_{\text{res}}$ before differentiating it, as done in SimSiam [Chen and He, 2021].
```

## Remarks

- The expectations are over the data distribution, so there is no sampling noise. Time is continuous, so there is no step size. The predictor is exact, so it has no dynamics of its own.
- The gradients are those in the space of square-integrable functions. For a network with parameters the flow of the function is a different one.
- The target is the online encoder itself with a stopped gradient, as in SimSiam. A target that follows the online network by a moving average, as in BYOL, is not this flow, but it has the same equilibria (footnote 2 of the source, which cites Ponce et al. 2026).
- The velocity is in general not the gradient of any function of the two encoders (Section 4.1 of the source).
