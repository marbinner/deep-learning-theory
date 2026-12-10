---
type: assumption
summary: The smallest eigenvalue of the matrix that drives a linear flow stays above one positive constant at every time, so the flow is a uniform contraction instead of one that may stall in some direction.
axis: trajectory
source: "[[tian2021dynamics]]"
locator: "Theorem 2, and its proof in Appendix A"
review: draft
---

For a linear flow $\frac{\mathrm{d}}{\mathrm{d}t} v = -M(t) v$ with $M(t)$ symmetric and positive semi-definite at every time, a **lower bound on the smallest eigenvalue of the update matrix** holds when there is a constant $\lambda_0 > 0$ with

$$\inf_{t \ge 0} \lambda_{\min}(M(t)) \ge \lambda_0 .$$

Positive semi-definiteness alone does not make the norm of $v$ decay: a zero eigenvalue leaves its direction constant, and an eigenvalue that tends to zero slows the decay in its direction without bound. The condition excludes both by asking for one constant that holds at every time.

```quote
If the minimal eigenvalue $\lambda_{\min}(H(t))$ over time is bounded below, $\inf_{t\geq 0}\lambda_{\min}(H(t))\geq\lambda_{0}>0$, then $W(t)\rightarrow 0$.
```

> [!notation]
> - $v$ — the vector the flow acts on, here $\operatorname{vec}(W^{(1)})$.
> - $M$ — the update matrix of the dynamics without the stop-gradient: $\frac{\mathrm{d}}{\mathrm{d}t}\operatorname{vec}(W^{(1)}) = -M(t)\operatorname{vec}(W^{(1)})$.
> - $\operatorname{vec}$ — the operator that stacks the columns of a matrix into one column.
> - $\lambda_0$ — the positive constant that bounds the smallest eigenvalue of $M(t)$ from below.

## Remarks

- The source writes the update matrix as `H(t)` and the vector of weights as `W(t)`; this wiki writes $M$ and $v$, because $H$ is the Hessian and $W$ a weight matrix throughout the wiki.
- The condition is on the run and not on the setup: the update matrix of the model changes as the predictor and the data change along the flow, so a bound at each time does not follow from any one property of the data or the initialization. The source states it as the hypothesis of Theorem 2 and uses it in Appendix A to apply its Lemma 2.
- The same shape of condition appears in the source's Theorem 3, for the matrix that governs the commutator of the predictor and the correlation matrix of its inputs.
