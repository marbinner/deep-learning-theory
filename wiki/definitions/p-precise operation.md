---
type: definition
kind: property
axis: architecture
summary: An operation on $q$-bit values is $q$-precise if applying its rounded realization to rounded inputs gives the rounded value of the exact operation.
source: "[[merrill2025little]]"
locator: "Section 2.2, Definition 4"
review: draft
---

Let a datatype assign a numerical value to each string of $q$ bits, and let a number be rounded to the nearest value of the datatype. A $q$-bit realization of an operation is **$q$-precise** if, for every exactly representable tuple of inputs, applying the realization to the $q$-bit representations returns the $q$-bit representation nearest to the exact value of the operation on those inputs. The source writes the bit precision as `p`; this note writes it $q$ because $p$ is the number of parameters in this wiki.

```quote
Let $f:\mathbb{R}^{k}\to\mathbb{R}$ be
an operation
with $p$-precision realization $\tilde{f}:\mathbb{D}_{p}^{k}\to\mathbb{D}_{p}$.
We say $\tilde{f}$ is $p$-precise if, for any $x_{1},\ldots,x_{k}\in\mathbb{R}$ exactly representable in $\mathbb{D}_{p}$,

$$[f(x_{1},\ldots,x_{k})]_{\mathbb{D}_{p}}=\tilde{f}([x_{1}]_{\mathbb{D}_{p}},\ldots,[x_{k}]_{\mathbb{D}_{p}}).$$
```

> [!notation]
> - $q$ — the number of bits of the datatype; the source writes it `p`.

## Remarks

- The source applies the definition to the summation in attention heads, viewed as an operation of many inputs, and to layer-norm as a single operation on vectors of length $m$ (Section 2.2).
- The source notes that polynomial-precision rational arithmetic satisfies the definition, while fixed-precision transformers do not because only a constant number of bits is correct (Section 2.2).
