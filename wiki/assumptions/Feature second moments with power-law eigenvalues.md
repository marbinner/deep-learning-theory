---
type: assumption
summary: The eigenvalues of the second-moment matrix of the features fall as a power of their rank, the i-th as i to the power minus one minus a decay exponent.
axis: data
source: "[[bahri2024explaining]]"
locator: "Section 2.3.2"
review: draft
---

The second-moment matrix of the teacher's features over the input distribution has eigenvalues $\mu_i = i^{-(1+\beta)}$ in decreasing order, for a decay exponent $\beta > 0$. In a kernel model this is the spectrum of the kernel's covariance.

```quote
This spectrum is often well described by a power-law, where eigenvalues $\lambda_{i}$ satisfy $\lambda_{i}=\frac{1}{i^{1+\alpha_{K}}}$.
```

> [!notation]
> - $\mu_i$ — the eigenvalues of the covariance of the features, in decreasing order.
> - $\beta$ — the exponent of the power-law decay of the kernel spectrum.

## Remarks

- The source writes the eigenvalues as `λ_i` and the decay exponent as `α_K`. It shows such spectra for features of random ReLU networks on pooled MNIST (its Figure 2b).
