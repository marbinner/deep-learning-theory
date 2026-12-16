---
type: assumption
summary: The initial factor is drawn generically at one of three fixed Frobenius norms and at two different ranks, with each setting averaged over three trials.
axis: initialization
source: "[[eftekhari2020limitations]]"
locator: "Example 1.1 and Figures 1–3"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

The gradient descent runs of [[eftekhari2020limitations]] compare initial factors $U_0 \in \mathbb{R}^{D \times D}$ of the same Frobenius norm but two different ranks, for each of the three norms

$$\lVert U_0 \rVert_{\mathrm{F}} \in \{10^{-3}, 1, 10^{3}\},$$

with each initialization averaged over three trials. The source calls the two choices low-rank and high-rank and does not state their numerical values in the text.

```quote
Figure 1 shows the training error $\|\mathcal{A}(U_{k}U_{k}^{\top})-b\|_{2}^{2}$ and the test error $\|U_{k}U_{k}^{\top}-X^{\natural}\|_{\mathrm{F}}^{2}$ for a generic initialization $U_{0}\in\mathbb{R}^{d\times d}$ that is near the origin $(\|U_{0}\|_{\mathrm{F}}=10^{-3})$, and for two values of $\mathrm{rank}(U_{0})$, each averaged over three trials. Figure 2 shows the training and test errors for a generic initialization $U_{0}$ that is further away from the origin $(\|U_{0}\|_{\mathrm{F}}=1)$, and for two values of $\mathrm{rank}(U_{0})$, each averaged over three trials. Lastly, Figure 3 corresponds to initialization very far from the origin $(\|U_{0}\|_{\mathrm{F}}=10^{3})$.
```

> [!notation]
> - $U_0$ — the initial factor of the gradient flow.
> - $\mathrm{F}$ — the label of the Frobenius norm.

## Remarks

- The source writes the side length as `d` and the measurement vector as `b`; this note uses $D$ and $v$.
- The two ranks are compared at equal Frobenius norm, so the norm is held fixed while the rank varies; this is the comparison that the open problem [[Initialization and rank selection]] asks about.
