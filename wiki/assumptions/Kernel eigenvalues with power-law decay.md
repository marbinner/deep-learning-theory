---
type: assumption
summary: The eigenvalues of the kernel integral operator with respect to the distribution of the inputs decay as a power law in the mode index.
axis: data
source: "[[bordelon2020spectrum]]"
locator: "SI Section 4, equation (SI.38)"
review: draft
---

The eigenvalues $\mu_\rho$ of the kernel integral operator with respect to the distribution of the inputs, in decreasing order, decay as a power law in the mode index: $\mu_\rho \asymp \rho^{-q}$ for some $q > 0$. The source writes this as `\lambda_{\rho}=\rho^{-b}`.

```quote
To illustrate the dependence of the learning curves on the choice of kernel and target function, we consider a case where both have power law spectra. Specifically, we assume that $\lambda_{\rho}=\rho^{-b}$ and $a_{\rho}^{2}\equiv\overline{w}_{\rho}^{2}\lambda_{\rho}=\rho^{-a}$ for $\rho=1,2,...$. [...]
```

> [!notation]
> - $\rho$ — the index of the modes of the kernel, ordered by decreasing eigenvalue.
> - $\mu_\rho$ — the $\rho$-th eigenvalue of the kernel integral operator with respect to the distribution of the inputs; the source writes it `\lambda_{\rho}`.
> - $q$ — the exponent of the power-law decay of the kernel's eigenvalues; the source writes it `b`.

## Remarks

- The kernel's eigenvalues are those of its Mercer decomposition with respect to the probability measure that generates the data (the source's equation (6)), so the decay exponent $q$ is a property of the kernel and of the distribution of the inputs together: change the input distribution and $q$ changes with it. This is the condition on the data that the power-law fall of the risk rests on; the statement it conditions is [[The total error of kernel regression with power-law spectra falls as a power law]].
- The source states the power law as an assumption of the example of SI Section 4, with no inequality on $b$; the condition $q > 0$ is this wiki's reading, needed for the sums over modes to be replaced by the integrals of equations (SI.38) to (SI.40).
- [[Feature second moments with power-law eigenvalues]] is the analogous condition on the second-moment matrix of a teacher's features in a linear random-feature model; the two conditions are on different objects, the kernel's own spectrum here and the feature covariance there.