---
type: assumption
aliases: [Independent Gaussian design scaled by sample size]
summary: The design matrix has independent Gaussian columns with covariance equal to the identity matrix divided by the sample size.
axis: data
source: "[[decleves2026statistical]]"
locator: "Section 2.1, unnumbered display before Eq. (1)"
models: ["[[Diagonal linear network]]"]
review: draft
---

The design matrix $X \in \mathbb{R}^{n \times d}$ has columns $X_j$, $j = 1, \dots, d$, drawn independently from $\mathcal{N}(0, I_n / n)$, so every entry is an independent Gaussian draw of mean zero and variance $1/n$, and the noise is independent of $X$.

```quote
We observe a design matrix $\mathbf{X}\in\mathbb{R}^{n\times d}$ and a response vector $\mathbf{y}\in\mathbb{R}^{n}$ generated as
$$\textstyle\mathbf{y}=\mathbf{X}\beta^{\star}+\frac{\sigma}{\sqrt{n}}\varepsilon,\qquad\mathbf{X}_{j}\overset{\mathrm{i.i.d.}}{\sim}\mathcal{N}\big(0,\frac{1}{n}I_{n}\big),\qquad\varepsilon\sim\mathcal{N}(0,I_{n}),$$
```

## Remarks

- The source writes the design in matrix form with columns indexed by $j$; this note keeps that notation and writes the input dimension as $d$, as [[Notation for data and models]] does.
- The scaling $1/n$ is the normalization in which the sample-size thresholds of the sparse recovery results are stated.
