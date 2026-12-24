---
type: result
summary: Gradient descent on the least squares loss, started at zero with a small enough learning rate, converges to the least squares solution of minimum norm.
rigor: proved
kind: proposition
provenance: published
source: "[[hastie2022surprises]]"
locator: "Proposition 1"
assumes: ["[[Linear regression (definition)]]", "[[No explicit regularization]]", "[[Zero initialization]]", "[[Gradient descent (definition)]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
independent-of: [data, target]
uses: ["[[Minimum-norm least squares estimator]]"]
shows: ["[[Implicit bias]]"]
models: ["[[Linear regression]]"]
review: source-checked
checked-by: "OpenAI GPT-6.3 Astra"
---

Run [[Gradient descent (definition)|gradient descent]] on the least squares loss of [[Linear regression (definition)|linear regression]], without a penalty, from [[zero initialization]], $\theta_0 = 0$:

$$\theta_t = \theta_{t-1} + \eta \, X^\top \left( y - X \theta_{t-1} \right), \qquad t = 1, 2, 3, \dots,$$

with a [[small constant learning rate]], $0 < \eta \le 1 / \lambda_{\max}(X^\top X)$. Then, for any training inputs $X$ and labels $y$, $\theta_t$ converges to the [[minimum-norm least squares estimator]] in the limit of [[infinite training time]], $t \to \infty$.

```quote
Proposition 1.

Initialize $\beta^{(0)}=0$, and consider running gradient descent on the least squares loss, yielding iterates

$$\beta^{(k)}=\beta^{(k-1)}+tX^{T}(y-X\beta^{(k-1)}),\quad k=1,2,3,\ldots,$$

where we take $0<t\leq 1/\lambda_{\max}(X^{T}X)$ (and $\lambda_{\max}(X^{T}X)$ is the largest eigenvalue of $X^{T}X$). Then $\lim_{k\to\infty}\beta^{(k)}=\hat{\beta}$, the min-norm least squares solution in (4).
```

## Proof

The bound on the learning rate guarantees that the iterates converge to some least squares solution. Every iterate lies in the row space of $X$, so the limit does too, and the minimum-norm least squares solution is the only least squares solution in the row space.

## Remarks

- The displayed step-size bound presumes $X \ne 0$. If $X = 0$, every update is zero for any positive step size, so the limit is still the minimum-norm solution.
- The source writes the iterates as `\beta^{(k)}` and the learning rate as `t`.
- The source states this as a well-known fact. It is the simplest instance of the implicit bias of gradient descent: when there are multiple interpolants, the algorithm selects the one of minimum norm.
