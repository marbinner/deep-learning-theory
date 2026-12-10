---
type: assumption
aliases: [Sample size between two powers of the dimension]
summary: The number of training examples grows with the input dimension but stays below a power of it, in a window from $d^k \log d$ to $d^{k+1-\gamma}$.
axis: regime
source: "[[ghorbani2021linearized]]"
locator: "Theorem 4"
review: draft
---

Let $d$ be the input dimension and $n$ the number of training examples. The sample size grows with the dimension but more slowly than a power of it: for an integer $k$ and a constant $\gamma > 0$, however small,

$$d^{k} \log d \ll n \le d^{k+1-\gamma}$$

as $d \to \infty$. The source states this window in Theorem 4 and the one-sided condition $n \le d^{k+1-\gamma}$ in Theorem 3, without giving a reason for either end; the proof of Theorem 4 uses the lower end to make an error term $o_{d,\mathbb{P}}(1)$ (Section 10). The one-sided condition is the one [[Kernel methods need polynomially many samples in the degree of the target]] states, with a sequence tending to infinity in place of the fixed $\gamma$.

```quote
Assume $\omega_{d}(d^{\ell}\log d)\leq n\leq O_{d}(d^{\ell+1-\delta})$ for some integer $\ell$ and $\delta>0$.
[...]
Assume $n\leq d^{\ell+1-\delta_{d}}$ for a fixed integer $\ell$ and any sequence $\delta_{d}$ such that $\delta_{d}^{2}\log d\to\infty$
(in particular, $n\leq d^{\ell+1-\delta}$ is sufficient for any fixed $\delta>0$).
```

> [!notation]
> - $\gamma$ — a positive constant, however small.

## Remarks

- The source writes the degree `\ell`, the constant `\delta` and the sample-size window with `\omega_{d}` and `O_{d}`; this note writes $k$ and $\gamma$, because $\ell$ is the loss in this wiki's notation ([[Notation for training]]). The two statements above are the opening lines of Theorem 4 and of Theorem 3 of the source.
- This condition does not imply [[Proportional asymptotics]]: there the ratios of the sizes converge to constants, here the sample size is a power of the dimension and the ratios need not converge. A result that assumes both is stated under both.
- The condition says nothing about the number of parameters or the width of a model; for those, see [[More parameters than samples]] and [[Number of samples much larger than the input dimension]].
