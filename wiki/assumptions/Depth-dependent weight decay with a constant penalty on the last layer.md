---
type: assumption
summary: The last layer has a constant L2 penalty and all other penalized parameters have a penalty vanishing faster than one over log depth.
axis: [objective, regime]
source: "[[sukenik2025neural]]"
locator: "Theorem 4.6"
review: draft
---

The training objective has an [[L2 regularization (definition)|L2 penalty]] with strength $\lambda_L$ on the weight matrix $W^{(L)}$ of the last layer, where $\lambda_L$ does not depend on the depth $L$, and a penalty with strength $\lambda(L)$ on the other penalized parameters $\theta_{\mathrm{pen}}$ (those other than biases and embedding parameters), where

$$\lambda(L)=o\bigl(1/\log L\bigr).$$

```quote
#### Theorem 4.6 .

Let the architecture be $L$-RN2 or $L$-Tx2 for x $\in\{1,2\}$. Assume the inner dimension of the $L$-Tx1 is at least $2V+2$ and the inner dimension of $L$-RN1 is at least 4. Consider the optimization problem

$\displaystyle\underset{\theta}{\min}\,\,$
$\displaystyle\mathcal{L}(f_{\theta}(X),Y)+\frac{\lambda_{L}}{2}\left\|W_{L}\right\|_{F}^{2}+\frac{\lambda(L)}{2}\left\lVert\bar{\theta}\right\rVert^{2},$

(11)

where $\lambda_{L}$ is a regularization on the weight matrix of the last layer that does not depend on $L$ and $\lambda(L)$ is a depth-dependent regularization s.t. $\lambda(L)=o(\log(L)^{-1}).$
```

> [!notation]
> - $\theta_{\mathrm{pen}}$ — the penalized parameters other than biases and embedding parameters.

## Remarks

- The source writes the other penalized parameters as `\bar{\theta}`; this note writes $\theta_{\mathrm{pen}}$.
- The source explains why the vanishing regularization is necessary: splitting a layer into two layers of half the scale keeps the sum of squared norms of the layers constant, so only a vanishing penalty lets the cost vanish with depth. It also notes that the condition cannot be relaxed to both $\lambda(L)$ and $\lambda_L$ vanishing.
