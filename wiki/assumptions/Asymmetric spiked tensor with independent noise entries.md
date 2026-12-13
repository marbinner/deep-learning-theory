---
type: assumption
summary: "The observed tensor is a rank-one tensor of unit vectors, possibly different along each axis, plus a noise tensor whose entries are all independent, of mean zero, variance one over the dimension and bounded moments."
axis: data
source: "[[benarous2021long]]"
locator: "Section 3, Eq. (3.1) and Assumption 3.1"
models: ["[[Tensor PCA]]"]
review: draft
---

The observation is a $k$-th order tensor in dimension $d$,

$$T = \beta\, v_1 \otimes v_2 \otimes \cdots \otimes v_k + Z ,$$

where $v_1, \dots, v_k \in \mathbb{S}^{d-1}$ are unknown unit vectors, $\beta \geq 0$ is the signal-to-noise ratio, and the entries of the noise tensor $Z$ are independent and identically distributed, with mean zero, variance $1/d$, and $\mathbb{E}[Z_{i_1 \cdots i_k}^{2s}] \leq C_s / d^{s}$ for every integer $s \geq 1$. Unlike the noise of the [[Spiked tensor model]], this noise is not symmetrized: all $d^k$ entries are independent. The vectors may be different: the source calls its model slightly more general than the asymmetric spiked tensor model of [[montanari2014statistical]], which takes $v_1 = \cdots = v_k$.

```quote
As an application of our main results Theorems 2.3 and 2.4 , in this section, we use them to study the asymmetric rank-one spiked tensor model as introduced in [ 51 ] : [...] $\bm{W}\in\otimes^{k}{\mathbb{R}}^{n}$ is a noise tensor. The entries of $\bm{W}$ are independent random variables with mean zero and variance $1/n$ .
```

> [!notation]
> - $T$ — the observed tensor.
> - $\beta$ — the signal-to-noise ratio.
> - $v$ — with an index from $1$ to $k$, the unknown unit vector of one axis of the tensor; their outer product is the signal.
> - $Z$ — the noise tensor, with independent entries.
> - $C_s$ — a constant that bounds the moment of order $2s$ of a noise entry times $d^s$.
> - $s$ — the order of a moment, a positive integer.

## Remarks

- The source writes the dimension `n`, the tensor `X` and the noise `W`; this note writes $d$, $T$ and $Z$, as the [[Spiked tensor model]] does.
- The noise need not be Gaussian: the condition asks only for independent entries with these moments (Assumption 3.1 of [[benarous2021long]]).
- Every unfolding of such a tensor is a rank-one matrix plus a matrix with independent entries, which is what lets the source apply its results on long random matrices. The noise of the symmetric model is symmetrized, so the entries of its unfoldings are not independent.
