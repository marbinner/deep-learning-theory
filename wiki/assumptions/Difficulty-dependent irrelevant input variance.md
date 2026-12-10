---
type: assumption
summary: Each input has relevant components of unit variance and irrelevant components whose variance is set by the example's difficulty, larger for harder examples.
axis: data
source: "[[saglietti2022analytical]]"
locator: "Section 2"
models: ["[[Teacher-student setup]]"]
review: draft
---

Each input is split into relevant components, drawn independently from a standard normal distribution, and irrelevant components whose variance $\sigma_{\mathrm{irr}}^2$ is set by the difficulty of the example: easy examples have a smaller variance, so the signal-to-noise ratio of the learning problem is higher, and hard examples have a larger one. The teacher depends only on the relevant components, so the irrelevant ones are pure noise.

```quote
we consider the variance for the irrelevant components to be sample-dependent $x_{i,j}^{\mu}\sim\mathcal{N}(0,\Delta^{\mu})$. A smaller variance in the irrelevant part induces a higher SNR in the student learning problem.
```

> [!notation]
> - $\sigma_{\mathrm{irr}}^2$ — the variance of the irrelevant components of an input, which sets the difficulty of the example.

## Remarks

- The source writes the variance as `Δ` with a superscript for the example; this note writes it $\sigma_{\mathrm{irr}}^2$, so that the source's letter is free for the expected convergence rate on the page.
- The source partitions the data into two difficulty levels, with variances $\sigma_{\mathrm{irr}}^2$ at two values, and presents the easy partition first in the curriculum condition (Section 2). A curriculum can have more than two levels, which the source says follows straightforwardly.
- The assumption is on the data: it fixes the distribution of the inputs, not the teacher, which is [[Sparse teacher]].
