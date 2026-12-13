---
type: result
summary: "Every unshared transformer of depth T, J heads and width d is simulated identically by a zero-bias looped transformer of the same depth, T loops, the same J heads and width (T+1)d+T."
rigor: proved
kind: theorem
provenance: published
source: "[[xie2026expressivity]]"
locator: "Theorem 1"
assumes: ["[[Exact-arithmetic transformer layer]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let the unshared transformer have $T$ layers, $J$ heads and width $d$, and run in exact real arithmetic. Then there is a looped transformer that simulates it identically on every input of $(\mathbb{R}^{d})^{s}$: the looped transformer has zero biases, $T$ loops, the same $J$ heads as the target and width $(T{+}1)d+T$, and its output at the last position after the last loop equals the output of the unshared transformer at the last position. The source writes the number of heads `H` and the input length `n`; this note writes them $J$ and $s$, as in [[A looped transformer composes n group elements in logarithmic depth]] and [[A nine-layer looped transformer runs SUBLEQ programs]].

```quote
Theorem 1. For all $T,H,d\geq 1$, every model in ${\color[rgb]{0,0.3516,0.6133}\textup{{TF}}}(T,H,d)$ is simulated identically on $(\mathbb{R}^{d})^{n}$ by a zero-bias model in ${\color[rgb]{0,0.3516,0.6133}\textup{{LT}}}(T,H,(T{+}1)d{+}T)$.
```

> [!notation]
> - $T$ — the number of layers of the unshared transformer and the number of loops of the looped one, as in [[A looped transformer composes n group elements in logarithmic depth]].
> - $J$ — the number of heads of the layer; the source writes it `H`.
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples.
> - $\mathrm{FLT}$, $\mathrm{LT}$, $\mathrm{TF}$ — the classes of frozen-KV looped, standard-looped and unshared transformers, written `FLT(T,H,d)`, `LT(T,H,d)` and `TF(T,H,d)` in the source; this note writes the letters upright. The width is the wiki's $d$, the input dimension.

## Proof

The source proves the theorem in Appendix E.1. The construction widens each input to $d'=(T{+}1)d+T$ by affine padding, and partitions the hidden state into $T+1$ disjoint width-$d$ data blocks and a $T$-bit one-hot clock that starts at the first bit. The shared layer packs the $T$ target layers onto the data blocks without interference: at loop $t$ only the block that holds the input of layer $t$ and the clock bit that selects it are nonzero, so only layer $t$ activates, with the clock bit supplying its per-layer biases even though the shared bias is zero. Each loop writes the updated representation into the next block, advances the clock and zeroes the block it leaves, so the exact $T$-layer output stands in the last block after the last loop.

## Remarks

- The simulation is identically: the looped transformer computes the same function as the unshared one, on every input, not an approximation of it. The overhead is in the width, $(T{+}1)d+T$ against $d$, and in the zero biases: the clock bits carry the per-layer biases that the shared block cannot hold.
- The theorem holds for every $T$, $J$ and $d$ at least one, in exact real arithmetic without LayerNorm, the condition [[Exact-arithmetic transformer layer]] records; the source's Limitations section says the constructions with decaying margins need $\Omega(\log s)$-bit precision in hardware.
- The result is about depth, not about parameters: the looped transformer has as many parameters as the unshared one times the width overhead, and the source does not claim a parameter saving here.
- The construction is explicit weights, not a training procedure: it says what some parameters compute, not what training finds. The source verifies the construction at $100\%$ exact accuracy in code (Section 5.3).
- The source relates the construction to the clock-routed layout of [[saunshi2025]], which assigns separate heads to each layer; this source keeps the head count fixed and widens the hidden state instead (Section 3.1).