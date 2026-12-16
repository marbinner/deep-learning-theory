---
type: assumption
summary: The target input is an invertible linear map of the source input and the corresponding label is unchanged.
axis: [data, target]
source: "[[lee2022surgical]]"
locator: "Section 3.1, Input perturbation"
review: draft
---

The target input is an invertible linear image of the source input, $x_{\mathrm{trg}} = A x_{\mathrm{src}}$, for an invertible matrix $A \in \mathbb{R}^{d \times d}$, and the label of the target example is the source label, $y_{\mathrm{trg}} = y_{\mathrm{src}}$. The source and target inputs are drawn from distributions $P_{\mathrm{src}}$ and $P_{\mathrm{trg}}$ with these paired inputs and labels.

> [!notation]
> - $x_{\mathrm{src}}$, $x_{\mathrm{trg}}$ — the source and target inputs.
> - $y_{\mathrm{src}}$, $y_{\mathrm{trg}}$ — the source and target labels.
> - $A$ — the invertible linear map from source inputs to target inputs.
> - $P_{\mathrm{src}}$, $P_{\mathrm{trg}}$ — the source and target data distributions.

```quote
Suppose that the target input is a “perturbed” or “corrupted” version of the source input: $x_{\mathsf{trg}}=Ax_{\mathsf{src}}$ for some invertible matrix $A\in\mathbb{R}^{n\times n}$, where the corresponding label is unchanged: $y_{\mathsf{trg}}=y_{\mathsf{src}}$. We note that this simplified perturbation class includes some common image corruptions as brightness shift and Gaussian blur as special cases, while others such as pixelation are similarly linear projections but non-invertible.
```

## Remarks

- The source calls this an “input perturbation” and notes that it abstracts input-level shifts such as brightness and blur. It keeps the label paired with the source input, so it is not a label shift.
- The source writes the input dimension as `n`; this note writes it as $d$.
- This condition is used in [[First-layer tuning can fit an invertible input perturbation that last-layer tuning cannot]].
