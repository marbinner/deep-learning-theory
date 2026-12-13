---
type: result
summary: "For T J d p = o(M/k² − k log M), if the frozen-KV looped transformer computes k-hop layered pointer chasing PC over a domain of size M, then it uses at least k loops."
rigor: proved
kind: theorem
provenance: published
source: "[[xie2026expressivity]]"
locator: "Theorem 4"
assumes: ["[[Finite-precision state with order-independent softmax sums]]", "[[Frozen-KV looped transformer]]", "[[The size product grows slower than the quadratic gap of the domain]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let the input have length $s$ with the query token at the last position, and let $k$-hop layered pointer chasing $\mathrm{PC}_{k,M}$ run over a domain of size $M$: the source gives $k$ functions on $\{0,\dots,M{-}1\}$ and a start $u_0$ in $\{0,\dots,M{-}1\}$, and the task outputs the parity — or identity — of the $k$-fold composition applied to $u_0$; the input holds $s=(k{+}1)M+1$ tokens — $kM$ edge tokens, $M$ layer-$k$ sinks and the query — and the query token is the last position. In the finite-precision tiled-softmax model with `p` bits per coordinate, if a frozen-KV looped transformer with $T$ loops, $J$ heads and width $d$ computes $\mathrm{PC}_{k,M}$ and $TJdp=o(M/k^{2}-k\log M)$, then $T\geq k$. The source writes the number of heads `H`, the domain size `m` and the input length `n`; this note writes them $J$, $M$ and $s$, as in [[xie2026expressivity]].

```quote
Lemma 1 constrains both sequential cross-partition rounds (at most $T$) and total cross-partition bandwidth (at most $O(THdp)$ bits). We witness these two orthogonal bottlenecks in turn. [...] Combining Lemma 1 with the $(k{-}1)$-round Alice-first lower bound of Nisan and Wigderson (1991) forces at least $k$ loops with no factor-$2$ loss. [...] Theorem 4. For $THdp=o(m/k^{2}-k\log m)$, if ${\color[rgb]{0.7227,0.2617,0.1055}\textup{{PC}}}_{k,m}\in{\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}(T,H,d)$, then $T\geq k$.
```

> [!notation]
> - $T$ — the number of loops, as in [[A looped transformer composes n group elements in logarithmic depth]].
> - $J$ — the number of heads of the layer; the source writes it `H`.
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples.
> - $M$ — the domain size of the pointer-chasing task; the source writes it `m`, and the wiki's $m$ is the width.
> - $\mathrm{PC}$ — layered pointer chasing, the task the theorem bounds; the source writes it `$\mathrm{PC}_{k,m}$`.

## Proof

The source proves the theorem in Appendix E.8 by [[A frozen-KV looped transformer is a two-party communication protocol|the communication protocol of Lemma 1]] together with the $(k{-}1)$-round Alice-first lower bound for $k$-hop pointer chasing of Nisan and Wigderson (1991): the $T$-loop model gives a $T$-round protocol, the task needs at least $k-1$ rounds, and the regime $TJdp=o(M/k^{2}-k\log M)$ puts the protocol's bandwidth inside the regime where the lower bound applies, so $T\geq k$ with no factor-of-two slack.

## Remarks

- The bound is on sequential rounds: every hop of the chain must pass through the single query state, because the cached context never updates and each round carries at most $O(Jdp)$ bits, in one direction, from the owner of the query state to the other party. The source calls this the round-complexity bottleneck and witnesses the bandwidth bottleneck separately, in [[Set disjointness needs linearly many loops when the key-value cache is frozen]].
- The bound is tight in the class: [[A frozen-KV transformer computes pointer chasing in logarithmically many loops|Theorem 5 of the source]] exhibits a single constant-width single-head parameter set that computes $\mathrm{PC}_{k,M}$ in $\mathrm{FLT}_{p}(k,1)$ at `p` $=O(\log(kM))$, and Corollary 3 of the source separates the classes for $k\geq 3$.
- The theorem holds under [[Finite-precision state with order-independent softmax sums]]: the source says the lower bounds require bounded precision, since one infinite-precision scalar can encode arbitrarily many bits, and excludes non-associative rounding schemes (Limitations). It holds for every $J$ and $d$ and does not restrict data, target, initialization, objective or algorithm; the regime it holds in is the one [[The size product grows slower than the quadratic gap of the domain]] records, the inequality $TJdp=o(M/k^{2}-k\log M)$ that the theorem states as its hypothesis, and the source's Limitations section says the inequality requires impractically large $M$, with its experiments testing the hop transition at $M=10$ instead.
- The theorem is a lower bound for every model of the class, whatever the parameters; the source reports that trained $\mathrm{FLT}(T,1)$ drops to near chance once $k$ exceeds $T$ (Section 5.2), which is consistent with it but not implied by it.
- The theorem bounds loops of the frozen architecture; it says nothing about optimization: the source's Limitations section says its theorems characterize representational expressivity, not what training finds.