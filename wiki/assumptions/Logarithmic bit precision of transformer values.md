---
type: assumption
summary: Every value computed by the transformer is stored with bit precision $O(\log N)$, where $N$ is the graph size or input length.
axis: architecture
source: "[[yehudai2025depth]]"
locator: "Section 3.1"
architectures: ["[[Transformers]]"]
review: draft
---

All values of the transformer have bit precision $O(\log N)$, where $N$ is the number of input tokens. The source writes the graph size as `n`; this note writes it $N$. This is the same asymptotic precision as [[Bounded-precision state]], and it is what lets the transformer represent positions and counts of size $N$.

```quote
The bit-precision of all our transformers will be $O(\log n)$, where $n$ is the number of input tokens. This is a common assumption in many previous works Sanford et al. (2024c); Sanford et al. (2024b); Merrill and Sabharwal (2023b); Merrill and Sabharwal (2024), and is relatively mild. It is also a necessary requirement for representing a number of size $n$, e.g. when having positional embeddings for $n$ tokens.
```

> [!notation]
> - $N$ — the graph size, equal to the number of input tokens under [[Node-adjacency tokenization]]; the source writes it `n`.

## Remarks

- Unlike [[Logarithmic-precision arithmetic]], this condition only fixes the bit precision of values; the source does not state a per-operation rounding requirement here.
- The source notes that precision of order $\log N$ is also necessary to represent positions of $N$ tokens (Section 3.1).
