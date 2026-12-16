---
type: assumption
summary: The sample size n grows so that the number N_r of degree-r spherical harmonics divided by n tends to a fixed positive constant.
axis: regime
source: "[[xiao2022precise]]"
locator: "Section 3 and Section 4, before Theorem 2"
review: draft
---

Fix an integer $r \ge 1$ and a constant $\alpha \in (0, \infty)$, held fixed as $d \to \infty$. The sample size $n$ grows with the input dimension so that

$$\frac{N_r}{n} \to \alpha,$$

where $N_r$ is the number of spherical harmonics of degree $r$ in dimension $d$, $N_r = d^r/r! + O(d^{r-1})$. Equivalently, $n = d^r/(\alpha\, r!)\,(1 + o(1))$, so the sample size is of order $d^r/r!$ with the ratio of the two held fixed.

```quote
The structure of the empirical kernel matrix $K({\bm{X}},{\bm{X}})$ plays a critical role in characterizing the sample-wise test error for the kernel ridge regressor associated to $K$. We assume the training set size scales polynomially, i.e. $m\sim d^{r}$ for some positive integer $r\in{\mathbb{N}}^{*}$. [...] In this section, we establish the average generalization error for the kernel regression in the asymptotic regime $N(d,r)/m\to\alpha$, for some $\alpha\in(0,\infty)$ and $r\geq 1$ fixed.
```

> [!notation]
> - $r$ — the fixed positive integer power of the input dimension: the critical spherical-harmonic degree of the sample scale.
> - $\alpha$ — the limiting ratio of the number of degree-$r$ harmonics to the sample size.
> - $N_k$ — the number of spherical harmonics of degree $k$ in dimension $d$; the source writes it `N(d,k)`.

## Remarks

- The source writes the sample size as `m`, which is the width in this wiki's notation; this note writes it $n$.
- The regime is one fixed degree at a time. For a sample size of order $d^r$, lower degrees have far fewer harmonics than samples, degree $r$ has a bounded ratio of harmonics to samples, and higher degrees have far more harmonics than samples ([[xiao2022precise]], Section 3).
- Because $N_k \sim d^k/k!$ at $k = r$, the scale is also written $n \asymp d^r/r!$, with the constants made explicit.
