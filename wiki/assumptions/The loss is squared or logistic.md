---
type: assumption
summary: "The loss is either the squared loss, or the logistic loss when the labels take the values minus one and plus one."
axis: objective
source: "[[kamath2021invariant]]"
locator: "Section 2, Setting A"
review: draft
---

The loss is either the squared loss on real-valued labels, or the logistic loss on labels in $\{-1, 1\}$.

```quote
$\mathcal{Y}\subseteq\mathbb{R}$, $\widehat{\mathcal{Y}}=\mathbb{R}$, and $\ell$ is either the square loss $\ell_{\mathrm{sq}}(\widehat{y},y):=\frac{1}{2}(\widehat{y}-y)^{2}$, or, when $\mathcal{Y}=\{-1,1\}$ (corresponding to binary classification), the logistic loss $\ell_{\mathrm{log}}(\widehat{y},y):=\log(1+\exp(-\widehat{y}y))$.
```

## Remarks

- The source states this as part of Setting A; the two options are the squared loss for real labels and the logistic loss for binary labels in $\{-1,1\}$.
- The label space is the separate condition of [[The label space is a subset of the real numbers]].
