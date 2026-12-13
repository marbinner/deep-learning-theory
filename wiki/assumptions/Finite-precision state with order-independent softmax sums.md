---
type: assumption
summary: "Each coordinate of the state carries a fixed number of bits, and the quantized softmax sums of the attention heads combine order-independently across any partition of the input."
axis: architecture
source: "[[xie2026expressivity]]"
locator: "Section 4.2, Finite-precision model"
review: draft
---

The state of the looped transformer carries a fixed number of bits per coordinate — the source writes the number `p` — and the attention of each head computes its softmax by the tiled rule: across any partition of the input positions, each side computes its partial sums of the quantized exponential weights in $O(dp)$ bits, the two partial sums are added order-independently, and one deterministic division produces the output. The source says this mirrors hardware implementations and places its lower and upper bounds in the same $O(Jdp)$-bit model, where $J$ is the number of heads and $d$ the width; the communication lower bounds of the source are stated for realizations that meet this condition, written $\mathrm{LT}_{p}$ and $\mathrm{FLT}_{p}$ in the source.

```quote
Communication lower bounds require bounded precision, since one infinite-precision scalar can encode arbitrarily many bits [...] We denote $p$-bit realizations of LT and FLT by ${\color[rgb]{0,0.3516,0.6133}\textup{{LT}}}_{p}(T,H,d)$ and ${\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}(T,H,d)$, with $p$ bits per coordinate. [...] Each head then adds the partial sums from $A$ and $B$ order-independently and performs one deterministic division. [...] This tiled softmax rule mirrors hardware implementations and places our lower and upper bounds in the same $O(Hdp)$-bit model (Appendix C).
```

> [!notation]
> - $\mathrm{FLT}$, $\mathrm{LT}$, $\mathrm{TF}$ — the classes of frozen-KV looped, standard-looped and unshared transformers, written `FLT(T,H,d)`, `LT(T,H,d)` and `TF(T,H,d)` in the source; this note writes the letters upright. The width is the wiki's $d$, the input dimension.
> - $J$ — the number of heads of the layer; the source writes it `H`.
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples; the source writes it `n`.

## Remarks

- The order-independent combination is what the source's Limitations section names: the lower bounds exclude infinite-precision encodings and non-associative rounding schemes, so a hardware implementation whose softmax sums depend on the order of the tiles is not covered.
- This is not [[Bounded-precision state]]: that condition bounds the number of bits by $O(\log s)$ on sequences of length $s$, while this condition fixes the number of bits and adds the tiled-softmax rule; the two are stated differently and neither implies the other.
- The source writes the number of bits per coordinate as `p`; this note writes it `p` as code, because $p$ is the number of trainable parameters in this wiki, as in [[Fixed-precision arithmetic]].