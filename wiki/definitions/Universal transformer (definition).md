---
type: definition
kind: object
axis: architecture
summary: A decoder-only transformer with $s$ initial layers, a block of $r$ layers repeated a number of times that depends on the input length, and $u$ final layers.
source: "[[merrill2025little]]"
locator: "Section 2, Definition 1"
architectures: ["[[Transformers]]"]
review: draft
---

An **$(s,r,u)$-universal transformer** is a decoder-only transformer built from $s$ initial layers, a block of $r$ repeated layers, and $u$ final layers. It has $h$ attention heads, model dimension $m$ divisible by $h$, and some feedforward width, together with a token embedding to rational vectors of dimension $m$, a positional encoding that separates position $1$ from other indices, and an unembedding to logits over the vocabulary. When unrolled to depth $J$ for an input of length $N$, it runs $s + r J + u$ layers in total: the first $s$ initial layers, then the $r$ repeated layers in order cycled $J$ times, then the $u$ final layers. The source usually takes $J=\lceil\log_2 N\rceil$. The source writes the number of final layers as `t`; this note writes it $u$ because $t$ is training time in this wiki.

```quote
We consider $(s,r,t)$-universal transformers, which are defined to have $s$ fixed initial layers at the start, a sequence of $r$ layers that is repeated some number of times based on the input length, and a sequence of $t$ fixed final/terminal layers. Thus, an $(s,r,t)$-universal transformer unrolled $d(n)$ times for input length $n$ has a total of $s+rd(n)+t$ layers.
```

> [!notation]
> - $s$, $r$, $u$ — the numbers of initial, repeated and final layers of an $(s,r,u)$-universal transformer; the source writes the last as `t`.
> - $N$ — the input sequence length; the source writes it `n`.
> - $J$ — the number of times the repeated block is unrolled at input length $N$; the source writes it `d(n)`.
> - $h$ — the number of attention heads in each layer.

## Remarks

- A standard $L$-layer transformer is $(L,0,0)$-universal, and a standard universal transformer with one repeated layer is $(0,1,0)$-universal (Section 2).
- In the source's default architecture the sublayers use averaging-hard attention ([[Saturated transformer (definition)]]), masked pre-norm, ReLU feedforward networks, and no positional encodings except a beginning-of-sequence token (Section 2 and Definitions 2–3).
- The source calls these transformers "looped" when the repeated layers are viewed as a single block applied repeatedly; the wiki's article on [[Looped transformers]] treats that family more generally.
