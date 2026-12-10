---
type: definition
kind: property
summary: The property of a trained model that its prediction approaches the constant prediction which minimizes the average loss on the training sample as the likelihood of the input under the training distribution falls.
source: "[[kang2023deep]]"
locator: "Section 3.1"
review: draft
---

**Reversion to the optimal constant solution** is the property of a trained model that, as the likelihood of an input under the training distribution decreases, its prediction approaches the optimal constant solution $c^\star$, the constant prediction that minimizes the average loss on the training sample:

$$c^\star = \arg\min_{c} \frac{1}{n}\sum_{i=1}^{n} \ell(c, y_i).$$

The property is about the direction in which the prediction moves as the input becomes more out of distribution, not about the prediction at any one input. In classification with the [[Cross-entropy loss]] it predicts a high-entropy distribution close to the marginal of the training labels; in regression with the squared loss it predicts the mean of the training labels.

> [!notation]
> - $c$ — a constant prediction: a prediction that does not depend on the input.
> - $c^\star$ — the optimal constant solution: the constant prediction that minimizes the average training loss.

```quote
More precisely, we define the OCS as

$$f^{*}_{\text{constant}}=\argmin_{f\in\mathbb{R}^{m}}\frac{1}{N}\sum_{1\leq i\leq N}\mathcal{L}(f,y_{i}).$$

Based on our observations, we hypothesize that as the likelihood of samples from $P_{\mathrm{OOD}}(x)$ under $P_{\mathrm{train}}(x)$ decreases, $f_{\hat{\theta}}(x)$ for $x\sim P_{\mathrm{OOD}}(x)$ tends to approach $f^{*}_{\mathrm{constant}}$.
```

## Remarks

- The source writes the optimal constant solution as `f^{*}_{\text{constant}}`, the number of training examples as `N`, and the loss as `\mathcal{L}`. This note writes $c^\star$ for the constant prediction and uses the wiki's $n$ and $\ell$.
- The source states the property as a hypothesis about trained networks, supported by experiments; the note defines the property, and [[Predictions on out-of-distribution inputs revert to the optimal constant solution]] reports the evidence.
- The source's setting is covariate shift: the test inputs are drawn from a distribution different from the training one, while the labels keep the conditional distribution of the training data. The hypothesis is that the prediction approaches $c^\star$ as the likelihood of the input under the training distribution falls, so the input need not lie outside the support of that distribution.
- The property is relative to a loss: a different loss has a different constant solution, which is why the source's experiments vary the loss.
