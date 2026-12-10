---
type: assumption
aliases: [Planted parity with correlated bits]
summary: The label is the parity of a planted set of bits, and the input distribution puts half its mass where the planted bits are fair and carry the signal through their product, so those bits correlate with the label.
axis: target
source: "[[daniely2020learning]]"
locator: "Section 2"
review: draft
---

The target is the parity $f_A(x) = \pm$ the product of the bits in a planted set $A$ of $k_1$ bits, for odd $k_1 \ge 3$ and $k_1 \le n_1/16$, where $n_1$ is the number of input bits and $x$ is a vector of $n_1$ bits in $\{-1, +1\}$. The distribution $\mathcal{D}_A$ draws $x$ from the uniform cube with probability $1/2$ and, with probability $1/2$, from the distribution that is uniform on the bits outside $A$ — whose correlations with the label are zero — and puts each bit of $A$ equal to $+1$ or $-1$ with probability $1/2$, so that the planted bits are fair and correlated with the label only through their product; the label is the parity in both cases. Under this distribution the bits of $A$ carry signal about the label, while under the uniform half no single bit does.

```quote
Let $A\subset[n]$ be some subset of size $|A|=k$, for some odd $k\geq 3$, and define $f_{A}$ to be the parity of the bits in $A$ [...] Let $\mathcal{D}_{A}^{(1)}$ be the uniform distribution on $\mathcal{X}$, and let $\mathcal{D}_{A}^{(2)}$ be the distribution that is uniform on all the bits in $[n]\setminus A$, and the bits in $A$ are all $1$ w.p. $\frac{1}{2}$ and $-1$ w.p. $\frac{1}{2}$.
```

> [!notation]
> - $n_1$ — the number of input bits. Here $n_1$ counts bits, not samples.
> - $k_1$ — the number of planted bits of the parity. Here $k_1$ is a count of bits, not an index.
> - $A$ — the set of $k_1$ planted bits.

## Remarks

- The second half of the distribution is what makes the parity learnable: there the planted bits are fair and their product is the label, so the gradient points toward them, while on the uniform half the parity is orthogonal to every single bit.
- This is not isotropic data. [[damian2022neural]] contrast a result of this kind with isotropic Gaussian data, where no information is extracted from the data distribution itself and features must come from higher-order correlations.
- It is the target of [[Gradient descent learns a planted parity that linear methods on any embedding cannot]].