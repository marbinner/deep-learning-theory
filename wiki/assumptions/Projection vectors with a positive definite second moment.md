---
type: assumption
summary: The projection vectors are drawn independently of the data from a distribution with a finite second moment and a positive definite covariance.
axis: algorithm
source: "[[song2020sliced]]"
locator: "Section 3.1 and Assumption 2"
review: draft
---

The projection vectors $v$ of the [[Sliced score matching objective]] are drawn independently of the data from a distribution $\nu$ whose second moment is finite and whose covariance is positive definite:

$$\mathbb{E}_{\nu}\left[\lVert v\rVert^2\right] < \infty, \qquad \mathbb{E}_{\nu}\left[vv^\top\right] \succ 0.$$

```quote
Here $\mathbf{v}\sim p_{\mathbf{v}}$ and $\mathbf{x}\sim p_{d}$ are independent, and we require $\mathbb{E}_{p_{\mathbf{v}}}[\mathbf{v}\mathbf{v}^{\intercal}]\succ 0$ and $\mathbb{E}_{p_{\mathbf{v}}}[\|\mathbf{v}\|_{2}^{2}]<\infty$. Many examples of $p_{\mathbf{v}}$ satisfy these requirements.
```

## Remarks

- The source writes the projection vector as `v` in bold and its distribution as `p_v`; this note writes $v$ and $\nu$.
- The distribution may be any that meets the two conditions; the source names the standard normal, the Rademacher distribution and the uniform distribution on the sphere as examples.
- The condition is on the estimator, not on the data: it fixes how the trace of the Jacobian is estimated. The source states it twice, in Section 3.1 and as Assumption 2 of Appendix B.2; this note quotes the first.