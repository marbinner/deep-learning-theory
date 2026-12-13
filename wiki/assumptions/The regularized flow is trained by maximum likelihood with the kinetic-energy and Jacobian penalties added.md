---
type: assumption
summary: The regularized flow is trained by maximizing the likelihood of the data under the flow with the kinetic-energy and Jacobian penalties added to the objective.
axis: objective
source: "[[finlay2020train]]"
locator: "Section 5, Eq. (17)"
review: draft
---

The training objective is the RNODE objective of Eq. (17): the negative log-likelihood of the flow's terminal density over the training data, plus the integrated kinetic-energy penalty $\kappa_{\mathrm{K}} \int_{0}^{T\,} \lVert v \rVert^2 \mathrm{d}\tau$ and the integrated squared Frobenius norm of the Jacobian penalty $\kappa_{\mathrm{J}} \int_{0}^{T\,} \lVert J \rVert_{\mathrm{F}}^2 \mathrm{d}\tau$, averaged over samples and input dimension.

```quote
All together, we propose modifying the objective function of the FFJORD continuous normalizing flow (Grathwohl et al., 2019) with the two regularization penalties of Sections 3 & 4. The proposed method is called RNODE, short for regularized neural ODE.
```

> [!notation]
> - $v$ — the velocity field of the flow; the source writes it `f`.
> - $T$ — the final time of the flow, as the source writes it.
> - $\kappa_{\mathrm{K}}$ — the strength of the kinetic-energy regularization; the source writes it `lambda_K`.
> - $\kappa_{\mathrm{J}}$ — the strength of the Jacobian regularization; the source writes it `lambda_J`.
> - $\tau$ — the running time inside the integrals of the two penalties; the source writes it `s`.
> - $\zeta$ — the state of the flow at time $\tau$; the source writes it `z`.
> - $J$ — the Jacobian $\partial v / \partial \zeta$ of the velocity field with respect to the state; the source writes it `grad f`.
> - $\mathrm{F}$ — the subscript that marks the Frobenius norm of a matrix.

## Remarks

- The objective is what the source optimizes; the kinetic-energy and Jacobian penalties are the two terms of Sections 3 and 4, and their strengths $\kappa_{\mathrm{K}}$, $\kappa_{\mathrm{J}}$ are hyperparameters of the run (Section 5).