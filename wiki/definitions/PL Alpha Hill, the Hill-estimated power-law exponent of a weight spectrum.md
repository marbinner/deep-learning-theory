---
type: definition
kind: quantity
summary: The power-law exponent of the tail of a layer's weight-spectrum eigenvalues, estimated with the Hill estimator on the largest half of them; the metric the TempBalance schedule assigns each layer's learning rate by.
source: "[[zhou2023temperature]]"
locator: "Section 3"
review: draft
---

For the weight matrix $\mathbf{W}^{(l)}$ of a layer $l$, let the correlation matrix $(\mathbf{W}^{(l)})^{\top}\mathbf{W}^{(l)}$ have ascending eigenvalues $v^{(l)}_1 \le \dots \le v^{(l)}_r$. The **Hill-estimated power-law exponent** `PL_Alpha_Hill` of the layer estimates the exponent of the power-law tail of the eigenvalues with the Hill estimator: with $q$ the number of largest eigenvalues it takes,

$$\texttt{PL\_Alpha\_Hill} = 1 + \frac{q}{\sum_{i=1}^{q} \log \frac{v^{(l)}_{r-i+1}}{v^{(l)}_{r-q}}}.$$

The source fixes $q = r/2$, the largest half of the eigenvalues, and uses this exponent as the layer-wise metric of [[Heavy-tailed self-regularization]]: a layer with a larger exponent is read as relatively undertrained and one with a smaller exponent as relatively overtrained, and the TempBalance schedule of [[zhou2023temperature]] assigns each layer a learning rate linear in it (Section 3).

```quote
To fit the PL distribution $p(\lambda)$ defined in (1), we use the Hill estimator (Hill, 1975; Xiao et al., 2023). [...] Then, the Hill estimator calculates PL_Alpha_Hill using the following: [...] We adopt $k=\frac{n}{2}$ in our experiments. [...] Choosing $k=\frac{n}{2}$ means using the largest half of the eigenvalues to estimate the slope.
```

> [!notation]
> - $\mathbf{W}^{(l)}$ — the weight matrix of layer $l$.
> - $v^{(l)}_i$ — the $i$-th ascending eigenvalue of the correlation matrix $(\mathbf{W}^{(l)})^{\top}\mathbf{W}^{(l)}$; $v^{(l)}_{r-i+1}$ is the $i$-th largest.
> - $q$ — the number of largest eigenvalues the Hill estimator uses; the source sets $q = r/2$.
> - $r$ — the number of eigenvalues of the correlation matrix of the layer.

## Remarks

- The exponent is not fitted by maximum likelihood, as [[Power-law exponent of a weight spectrum]] is with the Clauset–Shalizi–Newman method; that maximum-likelihood choice is that note's own. The two exponents are related by the reciprocal the source states in its Appendix A.2: a matrix whose ordered eigenvalues decay with an exponent written `s` by the source has a spectral density whose exponent is one plus the reciprocal of `s`, so `s` $= 1/(\texttt{PL\_Alpha\_Hill} - 1)$ (Appendix A.2, Figure 10).
- The source says the Hill estimator "is not the best estimator for fine-scale diagnostics" of heavy-tailed self-regularization theory but "is robust, and it suffices for our purposes" (Section 3), and that fixing $q$ for all layers gives more stable performance than searching $q$ per layer.
- The mapping from the exponent to the learning rates is scale-free: an arbitrary linear rescaling of the exponents leaves the assigned learning rates unchanged, because the rescaling cancels in the linear map (Section 3).
