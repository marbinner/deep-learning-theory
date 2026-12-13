---
type: result
summary: "At p = O(log(kM)) bits per coordinate, one constant-width single-head parameter set computes k-hop layered pointer chasing in k frozen-KV loops and in ceil(log2(k+1)) standard loops."
rigor: proved
kind: theorem
provenance: published
source: "[[xie2026expressivity]]"
locator: "Theorem 5, with Corollaries 2 and 3"
assumes: ["[[Finite-precision state with order-independent softmax sums]]", "[[Frozen-KV looped transformer]]"]
independent-of: [initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let $k$-hop layered pointer chasing $\mathrm{PC}_{k,M}$ run over a domain of size $M$ with input length $s=(k{+}1)M+1$. In the finite-precision tiled-softmax model at `p` $=O(\log(kM))$ bits per coordinate, there is a single constant-width, single-head parameter set — independent of $k$ and $M$ — that computes $\mathrm{PC}_{k,M}$ in the frozen-KV looped transformer with $k$ loops and one head, $\mathrm{FLT}_{p}(k,1)$, and in the standard looped transformer with $\lceil\log_{2}(k{+}1)\rceil$ loops and one head, $\mathrm{LT}_{p}(\lceil\log_{2}(k{+}1)\rceil,1)$, for all $k,M\geq 1$. Two corollaries follow: at `p` $=O(\log s)$ the frozen-KV loop hierarchy is strict, $\mathrm{FLT}_{p}(T)\subsetneq\mathrm{FLT}_{p}(T{+}1)$ for every $T\geq 1$ (Corollary 2), and for $k\geq 3$ and sufficiently large $M$ the task separates the classes, $\mathrm{PC}_{k,M}\in\mathrm{LT}_{p}(\lceil\log_{2}(k{+}1)\rceil,1)\setminus\mathrm{FLT}_{p}(k{-}1)$ (Corollary 3). The source writes the domain size `m` and the input length `n`; this note writes them $M$ and $s$, as in [[xie2026expressivity]].

```quote
Theorem 5. At precision $p=O(\log(km))$, there exists a single constant-width, single-head parameter set independent of $k$ and $m$ that computes ${\color[rgb]{0.7227,0.2617,0.1055}\textup{{PC}}}_{k,m}$ in both ${\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}(k,1)$ and ${\color[rgb]{0,0.3516,0.6133}\textup{{LT}}}_{p}(\lceil\log_{2}(k{+}1)\rceil,1)$ for all $k,m\geq 1$. [...] Corollary 2. At precision $p=O(\log n)$, ${\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}(T)\subsetneq{\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}(T{+}1)$ for every $T\geq 1$. [...] Corollary 3. At precision $p=O(\log(km))$, for every $k\geq 3$ and sufficiently large $m$, ${\color[rgb]{0.7227,0.2617,0.1055}\textup{{PC}}}_{k,m}\in{\color[rgb]{0,0.3516,0.6133}\textup{{LT}}}_{p}(\lceil\log_{2}(k{+}1)\rceil,1)\setminus{\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}(k{-}1)$.
```

> [!notation]
> - $T$ — the number of loops, as in [[A looped transformer composes n group elements in logarithmic depth]].
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples.
> - $M$ — the domain size of the pointer-chasing task; the source writes it `m`, and the wiki's $m$ is the width.
> - $\mathrm{PC}$ — layered pointer chasing, the task the theorem computes; the source writes it `$\mathrm{PC}_{k,m}$`.

## Proof

The source proves the theorem in Appendix E.9. The construction assigns each vertex of the layered graph a unique scalar ID for exact key lookup — the source indexes the vertices by their layer and a domain element — with one parameter set per layer that does not depend on $k$ or $M$. Under the frozen-KV cache the edges stay one-hop links: the query reads the column of its current vertex and advances one hop per loop, halting at the sink, so $k$ loops compute the task ([[A frozen-KV looped transformer needs k loops for k-hop pointer chasing|Theorem 4]] says $k$ is also needed). Under standard looping, parallel pointer doubling lets every edge token look up its successor in parallel and merge into a shortcut of $2^{t}$ hops at loop $t$, so after $T$ loops the query reaches layer two to the power $T$ minus one and $\lceil\log_{2}(k{+}1)\rceil$ loops suffice. The source says that although $\mathrm{LT}_{p}$ feeds rounded states forward, integer source keys pass untouched without attention rounding and the target error grows linearly over $O(\log k)$ loops, so `p` $=O(\log(kM))$ bits suffice. Corollary 2 is proved in Appendix E.10, and $\lceil\log_{2}(k{+}1)\rceil<k$ for $k\geq 3$ gives Corollary 3.

## Remarks

- The theorem makes the lower bound of [[A frozen-KV looped transformer needs k loops for k-hop pointer chasing]] tight in the class and gives the exponential separation the source promises: $k$ loops frozen against $\lceil\log_{2}(k{+}1)\rceil$ loops standard, with the same parameter set.
- The precision is part of the claim, not a footnote: the two bounds hold at `p` $=O(\log(kM))$ bits, and the source's analysis of LT's rounding says the target error grows linearly over $O(\log k)$ loops; [[A frozen-KV looped transformer is a two-party communication protocol|Lemma 1]] and its corollaries bound rounds and bandwidth in the same $O(Jdp)$-bit model.
- The theorem holds under [[Finite-precision state with order-independent softmax sums]]: the source's Limitations section says the lower bounds exclude infinite-precision encodings and non-associative rounding schemes. It holds for all $k,M\geq 1$ and does not restrict data, target, initialization, objective, algorithm or regime.
- The theorem is about what the parameter set computes, not about optimization: the source reports trained $\mathrm{LT}(T,1)$ reaching $100\%$ for every k at most two to the power $T$ minus one before dropping at k equal to two to the power $T$ (Section 5.2), which is consistent with the doubling bound but not implied by it.
- The source notes that even one initial LT loop evaluates $s^{2}>ks$ query–key pairs on this task, so LT's gain over pure FLT lies in loop count and fixed-loop expressivity rather than total attention work, and the hybrid schedule of the source's Corollary 4 interpolates between the two.