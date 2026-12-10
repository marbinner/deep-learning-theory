---
type: assumption
summary: The training objective adds a ridge penalty on the weights, whose strength the experimenter fixes.
axis: objective
source: "[[mignacco2020dynamical]]"
locator: "Section 2, Eq. (5)"
review: draft
---

The training objective is the empirical risk of the loss plus a ridge penalty on the weights,

$$\mathcal{H}(w)=\sum_{i=1}^{n}\ell\Bigl(y_i\,\varphi\Bigl(\frac{w^\top x_i}{\sqrt{d}}\Bigr)\Bigr)+\frac{\lambda}{2}\,\lVert w\rVert^2,$$

where $\lambda \ge 0$ is the strength of the penalty. The case $\lambda = 0$ is [[No explicit regularization|no explicit regularization]].

```quote
We study the dynamics of learning by
the empirical risk minimization of the loss

$$\mathcal{H}({\bf w})=\sum_{\mu=1}^{n}\ell\left[y_{\mu}\phi\left(\frac{{\bf w}^{\top}{\bf x}_{\mu}}{\sqrt{d}}\right)\right]+\frac{\lambda}{2}\|{\bf w}\|_{2}^{2},$$

(5)

```

## Remarks

- The source keeps $\lambda$ fixed as the dimension grows, so the penalty does not vanish in the high-dimensional limit (Section 2).
- With a penalty the two-cluster task has a unique minimizer for every $\lambda > 0$; without one the algorithm has an implicit bias, which the source cites rather than derives (Section 2).
