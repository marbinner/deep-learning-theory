---
type: definition
kind: quantity
summary: The expected loss of a predictor on test examples drawn from a distribution different from the training one.
source: "[[kumar2022fine]]"
locator: "Section 2, Eq. (2.1)"
review: draft
---

For a predictor $f$ and a loss $\ell$, the **out-of-distribution risk** is

$$R_{\mathrm{ood}}(f)=\mathbb{E}_{(x,y)\sim\mathcal{D}_{\mathrm{ood}}}\left[\ell(f(x),y)\right],$$

where $\mathcal{D}_{\mathrm{ood}}$ is a distribution of inputs and labels different from the distribution the training data were drawn from.

```quote
We also evaluate classifiers on their “out-of-distribution” (OOD) performance $L_{\mathsf{ood}}$ on test samples drawn from a new distribution $P_{\mathsf{ood}}$ that is different from $P_{\mathsf{id}}$.
```

> [!notation]
> - $R_{\mathrm{ood}}(f)$ — the out-of-distribution risk of the predictor $f$.
> - $\mathcal{D}_{\mathrm{ood}}$ — the out-of-distribution distribution.

## Remarks

- The source writes the risk as `L_ood` and the distribution as `P_ood`. This note writes $R_{\mathrm{ood}}$ and $\mathcal{D}_{\mathrm{ood}}$, following the wiki's $R$ for a risk and $\mathcal{D}$ for a distribution.
- The risk is an expectation over test examples only; the training data and the initial head are random and the expectation is not taken over them, unless a statement says so.