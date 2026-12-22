---
type: definition
kind: quantity
summary: The distance between two neighbouring eigenvalues of the neuron covariance paired with a signature matrix, which gradient flow on a two-layer linear network keeps constant.
source: "[[zhang2026global]]"
locator: "Definition 2.2 and Eq. (5)"
uses: ["[[Neuron covariance of a two-layer linear network]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let $\Gamma$ be the [[neuron covariance of a two-layer linear network]] with output dimension $c$ and input dimension $d$, and let $J = \operatorname{diag}(I_c, -I_d)$. Write $\delta_1 \le \dots \le \delta_{c+d}$ for the eigenvalues, with zeros counted, of the symmetric matrix $\Gamma^{1/2} J \, \Gamma^{1/2}$. The **support gap** of $\Gamma$ is

$$\operatorname{gap}(\Gamma) = \delta_{d+1} - \delta_d \ge 0 .$$

It is also the length of the interval of numbers $s$ for which $\Gamma - s J$ is positive semidefinite. If $\Gamma$ is positive definite, then $\Gamma^{1/2} J \, \Gamma^{1/2}$ has $d$ negative and $c$ positive eigenvalues, the gap is the distance between the two groups, and $\operatorname{gap}(\Gamma) \ge 2 \lambda_{\min}(\Gamma) > 0$.

```quote
For $\Sigma\succeq 0$, the support margins and their sum are

$$a_{\pm}(\Sigma):=\max\{a\geq 0:\Sigma\mp aJ\succeq 0\},\qquad g(\Sigma):=a_{+}(\Sigma)+a_{-}(\Sigma).$$ (4) [...] Thus $g(\Sigma)$ is an indexed spectral gap.
```

> [!notation]
> - $J$ — the signature matrix $\operatorname{diag}(I_c, -I_d)$, which has $+1$ for the output weights and $-1$ for the input weights.
> - $\delta_i$ — the $i$-th smallest eigenvalue of $\Gamma^{1/2} J \, \Gamma^{1/2}$, for $i$ from $1$ to $c + d$.
> - $\operatorname{gap}(\Gamma)$ — the support gap of the neuron covariance.
> - $s$ — a real number.

## Remarks

- The gap can be positive for a singular covariance. If the output weights start at zero and $W^{(1)\top}W^{(1)} = I_d$, then $\Gamma = \operatorname{diag}(0, I_d)$ and the gap is one (Remark 3.2 of the source, with input and output exchanged).
- The gap vanishes if the width is below both $c$ and $d$, because $\Gamma^{1/2} J\,\Gamma^{1/2}$ then has at most $m$ non-zero eigenvalues, at most $m$ on either side of zero, so that $\delta_d$ and $\delta_{d+1}$ are both zero.
- The source stacks the input weights first, which changes the sign of $J$ and leaves the gap as it is.
