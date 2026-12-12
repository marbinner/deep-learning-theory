---
type: definition
kind: object
family: loss
summary: A regression loss that is quadratic for small residuals and linear for large ones, so that large errors are penalized linearly rather than quadratically.
axis: objective
source: "[[meyer2019alternative]]"
locator: "Section 3.1, Equation 4"
task: regression
proper-scoring-rule:
review: draft
---

The **Huber loss** is a regression loss that is quadratic for small residuals and linear for large ones. Huber proposed it as a compromise between the absolute loss and the squared loss. For a prediction $\hat y$, a label $y$ and a threshold $\delta > 0$, let $r = \hat y - y$ be the residual. The loss is

$$\ell(\hat y, y) = \begin{cases} \frac{1}{2} r^2 & \text{if } |r| \le \delta, \\ \delta |r| - \frac{1}{2} \delta^2 & \text{if } |r| > \delta. \end{cases}$$

It is quadratic in the residual when the residual is at most $\delta$ in absolute value and linear beyond it, and the two pieces meet with the same value and the same first derivative at $|r| = \delta$.

```quote
Loss functions commonly used for regression are $L_{1}(x)=|x|$ and $L_{2}(x)=\frac{1}{2}x^{2}$. Both of these functions have advantages and disadvantages; $L_{1}$ is less sensitive to outliers in the data, but it is not differentiable at zero. Whereas, the $L_{2}$ is differentiable everywhere, but it is highly sensitive to outliers. Huber proposed the following loss as a compromise between the $L_{1}$ and $L_{2}$ losses [9]: $$H_{\alpha}(x)=\begin{cases}\frac{1}{2}x^{2},&|x|\leq\alpha\\ \alpha\left(|x|-\frac{1}{2}\alpha\right),&|x|>\alpha\end{cases}$$ where $\alpha\in\mathbb{R}^{+}$ is a positive real number that controls the transition from $L_{1}$ to $L_{2}$. The Huber loss is both differentiable everywhere and robust to outliers.
```

> [!notation]
> - $r$ — the residual of a prediction: $r = \hat y - y$.
> - $\delta$ — the threshold of the Huber loss: the absolute residual beyond which the loss is linear.

## Remarks

- Meyer writes the loss as `H_α(x)` with transition point `α`, and Huber (1964) writes the threshold as `k`; this note writes $\ell$ for the loss, $r = \hat y - y$ for the residual, and $\delta$ for the threshold, because `k` is reserved in the wiki for an index or a count. The source's `x` is the residual.
- The source attributes the loss to Huber (1964), who proposed it as a compromise between the absolute and squared losses (Section 3.1).
- The source states that the loss is differentiable everywhere and robust to outliers (Section 3.1).
- The source's transition point is a free parameter that has to be selected; the paper is about choosing it (Section 3.1).
