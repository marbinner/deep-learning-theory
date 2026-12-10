---
type: definition
kind: quantity
summary: The probability that a predictor's answer differs from the label, over the draw of the label from the prompt distribution given the input.
source: "[[xie2022explanation]]"
locator: "Section 2, In-context predictor and task"
review: draft
---

The **0-1 risk** of a predictor $f$ on a prompt distribution is the expected value of the indicator that the prediction differs from the label, over the draw of the test input and its label from the prompt distribution:

$$L_{0\text{-}1}(f) = \mathbb{E}_{x_{\mathrm{test}},\, y_{\mathrm{test}} \sim p_{\mathrm{prompt}}}\left[\mathbf{1}\{ f(x_{\mathrm{test}}) \neq y_{\mathrm{test}} \}\right].$$

A predictor has the optimal 0-1 risk when no other predictor has a smaller one.

> [!notation]
> - $L_{0\text{-}1}(f)$ — the 0-1 risk of the predictor $f$: the probability that $f$ differs from the label on a new test input.

```quote
We study the in-context predictor and its expected 0-1 error with $n$ examples $L_{\text{0-1}}(f_{n})=\mathbb{E}_{x_{\text{test}},y_{\text{test}}\sim p_{\text{prompt}}}[\mathbf{1}[f_{n}(x_{\text{test}})\neq y_{\text{test}}]]$. [...] Thus, the in-context predictor $f_{n}$ achieves the optimal 0-1 risk: [...]
```

## Remarks

- The source writes the 0-1 risk as `L_{0-1}(f_n)`; this wiki writes it $L_{0\text{-}1}(f)$, with the 0-1 loss the indicator that the prediction differs from the label.
- The risk is measured on the prompt distribution: the test input and its label are draws from the distribution that generates the prompt, not from the pretraining distribution.
- The 0-1 risk counts an error only when the predicted token differs from the label; it says nothing about how far the predicted distribution is from the true one. The source's Theorems 2 and 3 bound it through the multiclass logistic loss, assuming that the two losses have the same minimizers.
