---
type: result
summary: "Under the finite-precision tiled-softmax model, every T-loop frozen-KV looped transformer is simulated identically by an Alice-first T-round two-party communication protocol that sends O(Jdp) bits per round."
rigor: proved
kind: lemma
provenance: published
source: "[[xie2026expressivity]]"
locator: "Lemma 1"
assumes: ["[[Finite-precision state with order-independent softmax sums]]", "[[Frozen-KV looped transformer]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let the frozen-KV looped transformer run in the finite-precision tiled-softmax model, with $T$ loops, $J$ heads, width $d$ and `p` bits per coordinate, and let the input positions be split into two parts — the source writes them `A` and `B` — with the query token in the first, where each initial embedding depends only on its owner's input. Then every model of the class is simulated identically by an Alice-first $T$-round two-party communication protocol that transmits $O(Jdp)$ bits per round and $O(TJdp)$ bits in total: in round $t$ the owner of the query state sends it, together with her partial softmax sums, to the other party, who adds his own sums, divides, and computes the next query state locally. The source writes the number of heads `H`; this note writes it $J$, as in [[H3]].

```quote
Lemma 1. For any token partition $A\sqcup B=[n]$ with query token $n\in A$ in which each initial embedding ${\color[rgb]{0.418,0.2656,0.0664}\bm{\alpha}}_{i}^{(0)}$ depends only on its owner’s input, every model in ${\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}(T,H,d)$ is simulated identically by an Alice-first $T$-round two-party communication protocol transmitting $O(Hdp)$ bits per round ($O(THdp)$ bits in total).
```

> [!notation]
> - $T$ — the number of loops, as in [[A looped transformer composes n group elements in logarithmic depth]].
> - $J$ — the number of heads of the layer; the source writes it `H`.
> 
> - $\mathrm{FLT}$, $\mathrm{LT}$, $\mathrm{TF}$ — the classes of frozen-KV looped, standard-looped and unshared transformers, written `FLT(T,H,d)`, `LT(T,H,d)` and `TF(T,H,d)` in the source; this note writes the letters upright. The width is the wiki's $d$, the input dimension.

## Proof

The source proves the lemma in Appendix E.7. Because the keys and values of the context are frozen at the initial embeddings, every loop's attention reads the same cached context, and the only state that crosses between the two parties is the query state: the head computes its partial sums over the positions of each side in $O(dp)$ bits, the two partial sums are added order-independently and one deterministic division produces the output. A naive simulation keeps the query state at Alice and spends $2T$ messages; instead, ownership of the query state passes between the parties after each loop, so $T$ loops use exactly $T$ alternating messages, Alice speaking first.

## Remarks

- The lemma bounds both the sequential cross-partition rounds, at most $T$, and the total cross-partition bandwidth, at most $O(TJdp)$ bits; the source witnesses the two bottlenecks in turn, with the round bound on layered pointer chasing (Theorem 4) and the bandwidth bound on set disjointness (Theorem 6).
- The setting is the source's finite-precision tiled-softmax model, the condition [[Finite-precision state with order-independent softmax sums]] records: `p` bits per coordinate and partial sums that combine order-independently across the partition. The source's Limitations section says the lower bounds exclude infinite-precision encodings and non-associative rounding schemes.
- The protocol is Alice-first: Alice holds the query token and speaks first, and the round count matches the loop count with no factor-of-two loss, which is what the source's Theorem 4 needs to force $T\geq k$ on pointer chasing without slack.
- The lemma is about the architecture's communication, not about training: it says what every model of the class computes through its loops, whatever the parameters.
- The source derives the lemma from the frozen cache of the [[Frozen-KV looped transformer]]: a standard looped transformer refreshes its context every loop, so its cross-partition communication is not bounded by this argument; the hybrid schedule of the source's Corollary 4 runs a few standard loops before freezing, which shifts the cut.