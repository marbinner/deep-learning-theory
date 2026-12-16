---
type: assumption
summary: The initial singular values of the hidden layers, first hidden activation and loss satisfy the product lower bound of Assumption 4.3.
axis: initialization
source: "[[jacot2024wide]]"
locator: "Assumption 4.3"
review: draft
---

Let $\theta_0$ be the parameters at initialization and $W^{(l)}_0$ the initial weight matrix of layer $l$. Write
$\sigma_{\min}$ for the smallest non-zero singular value, $s_l = \sigma_{\min}(W^{(l)}_0)$, $u = \sigma_{\min}(\varphi(W^{(1)}_0 X))$, $q_{i\to j} = \prod_{l=i}^{j} s_l$, and $C_0(\theta_0) = \frac12\lVert Z_L^0 - Y\rVert_{\mathrm{F}}^2$ for the unregularized squared loss at initialization, with $Z_L^0$ the network output at initialization. The initialization satisfies

$$u q_{3\to L} \min\Bigl(u, \min_{l\in\{3,\dots,L\}} s_l\Bigr) \ge 8\gamma \sqrt{\Bigl(\frac{2}{\gamma}\Bigr)^L C_0(\theta_0)} .$$

```quote
Finally, we make the following assumption on the initialization.

#### Assumption 4.3 .

(Initial conditions)

$\displaystyle\lambda_{F}\lambda_{3\to L}\mathop{\rm min}\nolimits(\lambda_{F},\mathop{\rm min}\nolimits_{\ell\in\{3,\ldots,L\}}\lambda_{\ell})\geq 8\gamma\sqrt{\left(\frac{2}{\gamma}\right)^{L}C_{0}(\theta_{0})}.$
```

> [!notation]
> - $W^{(l)}_0$ — the weight matrix of layer $l$ at initialization.
> - $Z_L^0$ — the output of layer $L$ at initialization.
> - $\sigma_{\min}$ — the smallest non-zero singular value of a matrix.
> - $s_l$ — the smallest non-zero singular value of $W^{(l)}_0$.
> - $u$ — the smallest non-zero singular value of the first hidden layer's output at initialization.
> - $q_{i\to j}$ — the product of $s_l$ from $l=i$ to $j$.
> - $C_0(\theta_0)$ — the unregularized squared loss at initialization.
> - $Y$ — the matrix of one-hot class labels.
> - $\gamma$ — the lower bound on the activation derivative from [[Activation with derivative between gamma and one]].
> - $\mathrm{F}$ — the Frobenius norm, in $\lVert\cdot\rVert_{\mathrm{F}}$.

## Remarks

- The source writes the activation as `σ`; this note writes it $\varphi$.
- The source notes that the inequality can be satisfied by choosing a sufficiently small initialization for the second layer and a sufficiently large one for the remaining layers.
