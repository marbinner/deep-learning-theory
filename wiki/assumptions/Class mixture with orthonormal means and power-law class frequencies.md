---
type: assumption
summary: "The input is the mean of its class plus sub-Gaussian noise, the class means are orthonormal, and the class of rank i has a frequency proportional to a negative power of i."
axis: [data, target]
source: "[[tsiolis2026sgd]]"
locator: "Section 1.3, Eq. (1.1)"
uses: ["[[Zipfian class distribution]]"]
review: draft
---

There are $q$ classes. The label $y$ is class $i$ with probability

$$\omega_i = \frac{i^{-\alpha}}{Z}, \qquad Z = \sum_{k=1}^q k^{-\alpha}, \qquad \alpha > 0.$$

Given the label $i$, the input is $x = v_i + \xi_i$. The class means $v_1, \dots, v_q$ are orthonormal, and the noise $\xi_i$ has mean zero and is sub-Gaussian with parameter $\sigma$: $\mathbb{E}\exp(\langle u, \xi_i \rangle) \le \exp(\sigma^2 \lVert u \rVert^2 / 2)$ for every vector $u$. The number of classes is large and at most the input dimension, $1 \ll q \le d$.

```quote
We consider the problem of supervised classification on a $K$-component mixture model with orthonormal means and sub-Gaussian noise: [...] We are particularly interested in the high-dimensional regime where the input dimension as well as the number of classes are both extremely large, i.e., $1\ll K\leq d$.
```

> [!notation]
> - $q$ — the number of classes; the source writes it `K`.
> - $\omega_i$ — the frequency of class $i$; the source writes it `π_i`.
> - $\alpha$ — the exponent with which the class frequencies fall.
> - $Z$ — the constant that makes the class frequencies add up to one.
> - $v_i$ — the mean of the inputs of class $i$, a unit vector; the source writes it `μ_i`.
> - $\xi_i$ — the noise of an input of class $i$.
> - $u$ — any vector in $\mathbb{R}^d$.

## Remarks

- For $\alpha > 1$ the constant $Z$ stays bounded as the number of classes grows. For $\alpha \le 1$ it grows with it.
- With $\sigma = 0$ every input of a class is the same vector, as in [[Classes of one shared input vector with a linear softmax model]].
- The source allows means that are only nearly orthogonal (Appendix A.3).
