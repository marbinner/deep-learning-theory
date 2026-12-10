---
type: definition
kind: property
summary: The property of a multi-head network that each output head's subkernel aligns more with its own target than with the targets of the other heads.
uses: ["[[Neural tangent kernel (definition)]]", "[[Kernel-target alignment]]"]
source: "[[shan2021theory]]"
locator: "Section 4.3, Eq. (9)"
review: draft
---

A network with $E$ output heads has a **kernel specialization** when, for each head $e$, the diagonal block of its tangent kernel is more aligned with the target $y_e$ of that head than with the targets $y_{e'}$ of the other heads. The subkernel between heads $e$ and $e'$ is

$$G^{e,e'}(x, x') = \nabla_\theta f_e(x; \theta_t)^\top \nabla_\theta f_{e'}(x'; \theta_t),$$

and the source measures the property with a specialization matrix. Its entry for the pair of heads $(e, e')$ is the alignment of the diagonal subkernel $G^{e,e}$ with the label kernel $y_{e'} y_{e'}^\top$, divided by the mean over heads of the alignment of that head's diagonal subkernel with the same label kernel. The property holds when the diagonal entries, $e = e'$, are larger than the off-diagonal ones.

> [!notation]
> - $E$ — the number of output heads of the network.
> - $e$ — an index of an output head, from $1$ to $E$; $e'$ is another head.
> - $G^{e,e'}$ — the subkernel between output heads $e$ and $e'$.

```quote
Its own subkernel should learn features specific to its own target function, such that $\bm{K}^{c,c}$ becomes aligned with $\bm{y}_{c}$ but not $\bm{y}_{d\neq c}$. We call this phenomenon kernel specialization.

[...] we first define a kernel specialization matrix (KSM), defined as

$$\text{KSM}(c,d)\equiv\frac{A(\bm{K}^{c,c},\bm{y}_{d}{\bm{y}_{d}}^{T})}{C^{-1}\sum_{d^{\prime}=1}^{C}A(\bm{K}^{d^{\prime},d^{\prime}},\bm{y}^{d}{\bm{y}^{d}}^{T})}.$$
```

## Remarks

- The source writes `K^{c,c}` for a diagonal subkernel and `A(K, yy^T)` for the alignment of two kernels; this note writes $G^{e,e'}$ and describes the alignment in words, with the [[Kernel-target alignment]] as the quantity.
- The source defines the subkernel in Eq. (8) with one output index on each of the two inputs, and writes the alignment of two kernel matrices as its first argument.
- A specialization matrix close to the identity is the property; the source does not fix a threshold above which the property holds.
