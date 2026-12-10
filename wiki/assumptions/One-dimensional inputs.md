---
type: assumption
summary: The inputs are real numbers, so the input dimension is one.
axis: data
source: "[[savarese2019infinite]]"
locator: "Section 3, before Theorem 3.1"
review: draft
---

The inputs are real numbers: the input dimension is $d = 1$, and the functions of the setup map $\mathbb{R}$ to $\mathbb{R}$. A dataset is a finite set of pairs $(x_i, y_i)$ with real inputs $x_i$.

```quote
Our main result is an exact and complete characterization of $\overline{R}(f)$ for univariate functions: [...] For any $f:\mathbb{R}\to\mathbb{R}$, we have:

$$\overline{R}(f)=\max\left(\,\int_{-\infty}^{\infty}\!\!\!\!\!\left\lvert{f^{\prime\prime}(x)}\right\rvert\mathop{}\!\mathrm{d}x\,,\,\left\lvert{f^{\prime}(-\infty)+f^{\prime}(\infty)}\right\rvert\,\right)\,\leq\int_{-\infty}^{\infty}\!\!\!\!\!\left\lvert{f^{\prime\prime}(x)}\right\rvert\mathop{}\!\mathrm{d}x+2\inf_{x}\left\lvert{f^{\prime}(x)}\right\rvert$$

where $f^{\prime\prime}$ is the weak (distributional) 2nd derivative and so the integral is well defined even if $f$ is not differentiable, and is equal to the total variation of $f^{\prime}$.
```

## Remarks

- The condition is on the input space only: the labels are arbitrary real numbers, and no distribution on the inputs is assumed. A theorem stated for univariate functions says nothing about inputs in $\mathbb{R}^d$ for $d > 1$; the multivariate case is open in the source ([[savarese2019infinite]], Section 5).