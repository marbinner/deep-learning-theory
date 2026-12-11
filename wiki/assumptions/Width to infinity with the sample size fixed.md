---
type: assumption
summary: The widths of the hidden layers grow without bound while the number of samples and the depth stay fixed and the output dimension stays small relative to the width.
axis: regime
source: "[[zavatoneveth2022representation]]"
locator: "Section 2.2"
review: draft
---

Every hidden layer width grows without bound, $m_l \to \infty$ for $l = 1, \dots, L-1$, while the number of samples $n$, the output dimension and the depth $L$ stay fixed. More precisely, the widths grow together in fixed proportions, every ratio of two widths converging to a positive constant while the common scale $m \to \infty$; the input dimension may grow with the width without changing the result, while the output dimension and the depth must remain small relative to the width, and the sample size is fixed.

```quote
We consider the limit of large hidden layer widths $n_{1},n_{2},\ldots,n_{d-1}\to\infty$ with $n_{0}$, $n_{d}$, $p$, and $d$ fixed. More precisely, we consider a limit in which $n_{\ell}=\alpha_{\ell}n$ for $\ell=1,\ldots,d-1$, where $\alpha_{\ell}\in(0,\infty)$ and $n\to\infty$ [...] Importantly, we note that size of $n_{0}$ relative to $n$ is unimportant for our results, whereas $n_{d}/n$ and $d/n$ must be small
```

## Remarks

- This is the regime in which the prior over functions of the network tends to a Gaussian process, and in which the posterior tends to the posterior of that Gaussian process.
- It is not [[Proportional asymptotics]]: the sample size is fixed while the width grows, so the ratio $n/m$ tends to zero. The difference matters, because in the proportional limit the kernel is renormalized by an order parameter fixed by the data.
- [[bassetti2025feature]] use the same limit for the statement that the posterior mixing measure forgets the data as the width grows (Proposition 8).