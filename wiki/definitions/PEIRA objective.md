---
type: definition
kind: object
aliases: [PEIRA, Predictive Encoders through Inter-View Regressor Alignment]
summary: Minus half the trace of the ridge-optimal linear predictor between the embeddings of two views, plus a penalty on the size of the embeddings.
axis: objective
source: "[[arbel2026peira]]"
locator: "Equation (6)"
uses: ["[[Ridge-regularized symmetric prediction loss]]"]
review: draft
---

Let $P = C_{\mathrm{cross}}(C_{\mathrm{in}} + \lambda I)^{-1}$ be the predictor that minimizes the [[Ridge-regularized symmetric prediction loss]] for [[Square-integrable encoders with a linear predictor|two encoders $U$ and $V$]]. The **PEIRA objective** is

$$\mathcal{L}_{\mathrm{PEIRA}}(U, V) = -\frac12 \operatorname{tr} P + \frac{\lambda}{2}\Bigl( \mathbb{E}\lVert U(x_1) \rVert^2 + \mathbb{E}\lVert V(x_2) \rVert^2 \Bigr) .$$

It is a function of the two encoders alone, and it is differentiated through both of them and through the predictor. There is no stopped gradient.

```quote
Thus, instead of $\mathcal{P}_{\text{res}}$, we propose to minimize the PEIRA (for Predictive Encoders through Inter-View Regressor Alignment) objective: $\displaystyle\mathcal{E}_{\text{PEIRA}}(U,V)=-\frac{1}{2}Tr\!\bigl(P_{U,V}\bigr)+\frac{\lambda}{2}\left(\left\lVert U\right\rVert_{2}^{2}+\left\lVert V\right\rVert_{2}^{2}\right).$
```

> [!notation]
> - $\mathcal{L}_{\mathrm{PEIRA}}$ — the PEIRA objective, a function of the two encoders.

## Remarks

- For $\lambda < 1$ its gradient is Lipschitz with constant $4/\lambda$ in the space of square-integrable encoders (Proposition 5.1 of the source).
- In practice the source does not differentiate through the inverse. A second loss with $P$ and $(C_{\mathrm{in}} + \lambda I)^{-1}$ held fixed has the same gradient (Proposition 5.1), and the two matrices are computed from moving averages of the second moments over mini-batches (Section 5.2).
