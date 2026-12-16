---
type: definition
kind: quantity
aliases: [ell-order, ℓ-order]
summary: The local exponent with which a coordinate penalty changes as a magnitude of a fine-tuned coefficient grows, measuring whether the penalty favors sparsity.
source: "[[anguita2026theory]]"
locator: "Section 5.1"
review: draft
---

For the coordinate penalty $q_\nu$ of [[The fine-tuning interpolant minimizes a penalty set by the pretrained predictor and initialization scales]], with scale $\nu > 0$ and a coefficient $\hat\beta_{\mathrm{FT},j}$ of the predictor reached after fine-tuning, the **order** of the penalty is

$$\operatorname{ord}(\hat\beta_{\mathrm{FT},j}; \nu) := \frac{\partial \log q_\nu(\hat\beta_{\mathrm{FT},j})}{\partial \log |\hat\beta_{\mathrm{FT},j}|} .$$

A value of $1$ indicates a sparse, $\ell_1$-like bias, and a value of $2$ indicates a non-sparse, $\ell_2$-like bias.

> [!notation]
> - $\operatorname{ord}$ — the order of the coordinate penalty at a coefficient: the exponent of $|\hat\beta_{\mathrm{FT},j}|$ in the local scaling of $q_\nu$.

```quote
- 1.

The $\ell\text{-order}:=\tfrac{\partial\log q_{k_{d}}(\beta_{FT,d})}{\partial\log|\beta_{FT,d}|}$, measures whether the network benefits from sparsity. $\ell\text{-order}=1$ indicates a sparse inductive bias (e.g. the $\ell_{1}$-norm), whereas $\ell\text{-order}=2$ corresponds to a non-sparse inductive bias (e.g. the $\ell_{2}$-norm).
```

## Remarks

- The source writes `\ell\text{-order}` and indexes coordinates by $d$; this note writes $\operatorname{ord}$, uses the coordinate index $j$ of [[Notation for data and models]], and writes $\nu$ for the scale that the source calls `k`.
- [[lippl2024inductive]] introduces the same measure for the main-task coefficient of a penalty and calls it the "$\ell$-order"; [[anguita2026theory]] uses it for the downstream coefficient in fine-tuning.
