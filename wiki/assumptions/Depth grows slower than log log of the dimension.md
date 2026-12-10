---
type: assumption
axis: regime
summary: The depth of the target and of the learner grows with the input dimension, but slower than its logarithm taken twice.
source: "[[allen2020backward]]"
locator: "Theorem 1"
review: draft
---

The depth $L$ of the target network and of the learner network satisfies $L = o(\log \log d)$ as the input dimension $d$ grows. The source needs this because the target is of degree $2^L$ and its output has to stay bounded by a polynomial in $d$; the theorems of the paper are stated for $L = o(\log \log d)$, and the lower bound for kernels for $L \le (\log \log d)/100$.

```quote
In the parameter regime defined above, for every sufficiently large $d>0$, every $L=o\left(\log\log d\right)$, every $\varepsilon\in(0,1)$, consider any target network $G^{\star}(x)$ satisfying the above parameters. Then, given $N={\mathsf{poly}}(d/\varepsilon)$ i.i.d. samples $x$ from $\mathcal{D}$ with corresponding labels $G^{\star}(x)$, by applying Algorithm 1 (a variant of SGD) with over-parameterization $m={\mathsf{poly}}(d/\varepsilon)$ and learning rate $\eta=\frac{1}{{\mathsf{poly}}(d/\varepsilon)}$ over the training objective (2.3), with probability at least 0.99, we can find a learner network $F$ in time ${\mathsf{poly}}(d/\varepsilon)$ such that:
```

## Remarks

- This is a condition on which size is large and how fast it grows, not on the width of any layer; the widths are fixed by [[hierarchical target network]].
- The companion lower bound holds for a slightly different range, $L \le (\log \log d)/100$, which is inside the range above.
