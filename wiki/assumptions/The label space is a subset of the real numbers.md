---
type: assumption
summary: "The label space is a subset of the real numbers, and the predictor outputs real numbers."
axis: target
source: "[[kamath2021invariant]]"
locator: "Section 2, Setting A"
review: draft
---

The label space $\mathcal{Y}$ is a subset of the real numbers and the predictor takes values in $\mathbb{R}$.

```quote
$\mathcal{Y}\subseteq\mathbb{R}$, $\widehat{\mathcal{Y}}=\mathbb{R}$, and $\ell$ is either the square loss $\ell_{\mathrm{sq}}(\widehat{y},y):=\frac{1}{2}(\widehat{y}-y)^{2}$, or, when $\mathcal{Y}=\{-1,1\}$ (corresponding to binary classification), the logistic loss $\ell_{\mathrm{log}}(\widehat{y},y):=\log(1+\exp(-\widehat{y}y))$.
```

## Remarks

- The source states this as part of Setting A; the label space may be all real numbers for the squared loss or the two values $\{-1,1\}$ for the logistic loss.
- The loss is the separate condition of [[The loss is squared or logistic]].
