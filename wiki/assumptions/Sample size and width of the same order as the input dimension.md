---
type: assumption
summary: The sample size and the network width are both of order the input dimension, with bounded ratios and no assumed convergence of the ratios.
axis: regime
source: "[[dandi2023how]]"
locator: "Theorem 10; Appendix C.2, Theorem 4"
review: draft
---

The sample size $n$ and the width $m$ of the hidden layer satisfy $n,m = \Theta(d)$ as the input dimension $d \to \infty$: each of the ratios $n/d$ and $m/d$ is bounded above and below by positive constants. The ratios need not converge.

```quote
Assume that $n,p=\Theta(d)$, and that the vector $\bm{v}^{\star}=C_{1}(f^{*})$ defined in Theorem 5 is nonzero.
```

## Remarks

- The source states the same hypothesis as $n,p=\Theta(d)$ in Theorem 10 of Section 3.3 and in Theorem 4 of Appendix C.2; it writes the width as $p$, which this note writes as $m$.
- This condition is weaker than [[Proportional growth of samples, input dimension and width]], which requires $d/n$ and $d/m$ to converge to positive constants.
