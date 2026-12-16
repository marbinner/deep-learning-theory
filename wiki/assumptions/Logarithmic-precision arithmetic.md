---
type: assumption
summary: Values are encoded in $q=c\log N$ bits and every arithmetic operation of the transformer is $q$-precise.
axis: architecture
source: "[[merrill2025little]]"
locator: "Section 2.2"
implies: ["[[Bounded-precision state]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Scalars in the transformer are encoded as strings of $q$ bits, where $q=c\log_2 N$ for a fixed constant $c>0$ and input length $N$. Model parameters may not depend on $N$, but activations can. Every arithmetic operation in the computation graph — addition, multiplication, division, $\exp$, and layer-norm — is $q$-precise in the sense of [[p-precise operation]]: when applied to representable inputs, its $q$-bit realization returns the rounded value of the exact operation. The source writes the bit precision as `p`; this note writes it $q$ because $p$ is the number of parameters in this wiki.

```quote
We assume scalars are encoded as strings in $\{0,1\}^{p}$, with $p=c\log n$ for some fixed $c>0$.
[...]
Our constructions will be agnostic to the underlying details of $\mathbb{D}_{p}$.
Instead, we will minimally assume that, for some fixed $c$, all arithmetic operations in the transformer computation graph (addition, multiplication, division, $\exp$, and layer-norm) are $p$-precise for $p\geq c\log n$ in the following sense:
```

> [!notation]
> - $q$ — the bit precision of values; the source writes it `p`.
> - $c$ — the constant such that $q=c\log_2 N$ bits suffice.
> - $N$ — the input sequence length; the source writes it `n`.

## Remarks

- The assumption implies [[Bounded-precision state]], since each value carries $O(\log N)$ bits.
- The source notes that log-precision transformers are naturally covered by the assumption provided internal computation of attention and layer-norm uses enough precision, and that fixed-precision transformers with only $O(1)$ correct bits do not satisfy it (Section 2.2).
- This is stronger than merely storing $q$-bit values: it also requires each arithmetic operation, including the summation in attention and layer-norm, to round correctly on representable inputs (Section 2.2).
