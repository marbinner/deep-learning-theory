---
type: assumption
summary: The activation is three times continuously differentiable, its value at zero is zero, and its first three derivatives are bounded.
axis: architecture
source: "[[dandi2026deep]]"
locator: "Appendix A, Assumption 2"
review: draft
---

The activation $\varphi$ is three times continuously differentiable, $\varphi(0) = 0$, and $\varphi'$, $\varphi''$ and $\varphi'''$ are bounded.

```quote
is three times continuously differentiable, $\sigma(0)=0$ , and $\|\sigma^{\prime}\|_{\infty},\|\sigma^{\prime\prime}\|_{\infty},\|\sigma^{\prime\prime\prime}\|_{\infty}<\infty$ . [...] Under Assumptions 1–2, there exist constants $\tau,C>0$ such that the layerwise gradient descent run admits horizons
```

## Remarks

- The hyperbolic tangent satisfies it. ReLU does not, because it has no derivative at zero.
- For an odd activation such as the hyperbolic tangent the second derivative at zero is zero, and terms that carry the factor $\varphi''(0)$ vanish.
