---
type: assumption
axis: regime
summary: The number of samples is at most a small constant times the number of monomials of degree 2^(L-1) in the input dimension.
source: "[[allen2020backward]]"
locator: "Theorem H.1"
review: draft
---

The number of training samples satisfies

$$n \le \frac{1}{1000} \binom{d}{2^{L-1}},$$

where $d$ is the input dimension and $L$ the depth of the target network. The bound is the number of monomials of degree $2^{L-1}$ in $d$ variables, up to a constant, which is the number of features a non-hierarchical method has to estimate.

```quote
For every $d>1$, every $L\leq\frac{\log\log d}{100}$, every $\alpha_{L}<0.1$, every (Mercer) kernels $K:\mathbb{R}^{d\times d}\to\mathbb{R}$,
and $N\leq\frac{1}{1000}{d\choose 2^{L-1}}$,
for every $N$ i.i.d. samples $x^{(1)},\dots,x^{(N)}\sim\mathcal{N}(0,1)$,
the following holds for at least $99\%$ of the target functions $G^{\star}(x)$ in the aforementioned class (over the choice in $\mathcal{S}_{p}$).
```

## Remarks

- This is the regime of the lower bound of [[allen2020backward]], not of its upper bound: the theorem says that no kernel method succeeds with this many samples, and says nothing about more samples.
- The source writes the number of samples as `N`; this note writes it $n$.
