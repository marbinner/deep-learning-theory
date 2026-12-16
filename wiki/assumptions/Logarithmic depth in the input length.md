---
type: assumption
summary: The number of transformer layers grows as $\Theta(\log N)$ with the input length $N$, typically by applying a repeated block $\lceil\log_2 N\rceil$ times.
axis: regime
source: "[[merrill2025little]]"
locator: "Section 1"
architectures: ["[[Transformers]]"]
review: draft
---

The depth of the transformer grows logarithmically with the input length $N$: a universal transformer is unrolled $\Theta(\log N)$ times, so the total number of layers is the number of initial layers plus $r$ times $J$ plus the number of final layers, where $J=\Theta(\log N)$ is the number of times the repeated block is applied. In the source's main theorems $J=\lceil\log_2 N\rceil$. The source writes the input length as `n`; this note writes it $N$.

```quote
We capture the regime where depth grows minimally with context length, with the middle layers repeated $\Theta(\log n)$ times on contexts of length $n$.
```

> [!notation]
> - $N$ — the input sequence length; the source writes it `n`.
> - $J$ — the number of times the repeated block of layers is applied.
> - $r$ — the number of layers in the repeated block of [[Universal transformer (definition)]].

## Remarks

- This is not [[Constant depth as the input length grows]]: depth is not fixed but grows as the logarithm of the input length.
- The source's constructions are fully uniform: the parameters do not depend on $N$, and only the number of repeated-layer applications depends on $N$ (Section 2).
- The source compares this rate with width growing superpolynomially and chain-of-thought steps growing superlogarithmically (Section 6).
