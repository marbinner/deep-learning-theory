---
type: assumption
summary: The pretraining objective is the average over tasks of either the logistic loss or the exponential loss of the signed query prediction.
axis: objective
source: "[[frei2024trained]]"
locator: "Section 3.2, training loss displayed before Eq. (3.3)"
review: draft
---

The training objective is the average over the pretraining tasks of either the [[Logistic loss|logistic loss]] or the [[Exponential loss|exponential loss]] of the signed prediction of the query label.

```quote
For each task $\tau$, denote the embedding matrix $E_{\tau}$ as the one formed using labeled examples $(x_{\tau,i},y_{\tau_{i}})_{i=1}^{N}$ from Assumption 3.1 as per (3.1). We consider linear transformers which are trained on the prediction of the last token using the logistic or exponential loss, namely

$$\widehat{L}(W):=\frac{1}{B}\sum_{\tau=1}^{B}\ell\big(y_{\tau,N+1}\cdot\widehat{y}(E_{\tau};W)\big)),\qquad\ell\in\{q\mapsto\log(1+\exp(-q)),\,q\mapsto\exp(-q)\}.$$
```
