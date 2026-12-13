---
type: result
summary: "If the frozen-KV looped transformer computes set disjointness on two length-M bit strings, it needs Omega(M/(J d p)) loops at p bits per coordinate, while two single-head loops of a standard looped transformer compute it at p = O(log M)."
rigor: proved
kind: theorem
provenance: published
source: "[[xie2026expressivity]]"
locator: "Theorem 6"
assumes: ["[[Finite-precision state with order-independent softmax sums]]", "[[Frozen-KV looped transformer]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let the input hold two length-$M$ bit strings, one owned by each party and one query token, and let set disjointness $\mathrm{Disj}_{M}$ output whether the two strings share a one. In the finite-precision tiled-softmax model with `p` bits per coordinate, if a frozen-KV looped transformer with $T$ loops, $J$ heads and width $d$ computes $\mathrm{Disj}_{M}$, then $T=\Omega(M/(Jdp))$ loops. In contrast, a standard looped transformer with two single-head loops computes $\mathrm{Disj}_{M}$ at `p` $=O(\log M)$. The source writes the number of heads `H` and the domain size `m`; this note writes them $J$ and $M$, as in [[xie2026expressivity]].

```quote
Communication lower bounds require bounded precision, since one infinite-precision scalar can encode arbitrarily many bits (cf. Kozachinskiy et al. 2025). [...] Set Disjointness (${\color[rgb]{0.7227,0.2617,0.1055}\textup{{Disj}}}_{m}$) (Kalyanasundaram and Schnitger, 1987). Given ${\color[rgb]{0.418,0.2656,0.0664}\mathbf{x}},{\color[rgb]{0.418,0.2656,0.0664}\mathbf{y}}\in\{0,1\}^{m}$, output $\mathbf{1}\!\left[\forall u\in[m],\;x_{u}y_{u}=0\right]$ using $m$ Alice (${\color[rgb]{0.418,0.2656,0.0664}\mathbf{x}}$), $m$ Bob (${\color[rgb]{0.418,0.2656,0.0664}\mathbf{y}}$), and one query token. [...] Even without round restrictions, Lemma 1 caps total cross-partition communication at $O(THdp)$ bits. With the $\Omega(m)$-bit lower bound for ${\color[rgb]{0.7227,0.2617,0.1055}\textup{{Disj}}}_{m}$ (Kalyanasundaram and Schnitger, 1987; Razborov, 1992), this forces linearly many loops in ${\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}$. [...] In contrast, ${\color[rgb]{0.7227,0.2617,0.1055}\textup{{Disj}}}_{m}\in{\color[rgb]{0,0.3516,0.6133}\textup{{LT}}}_{p}(2,1)$ at precision $p=O(\log m)$. [...] For ${\color[rgb]{0,0.3516,0.6133}\textup{{LT}}}_{p}(2,1)$, loop 1 pairs each Alice token $x_{u}$ with Bob's matching token $y_{u}$ in parallel to write $x_{u}\wedge y_{u}=\operatorname{{\color[rgb]{0,0.4766,0.3672}ReLU}}(x_{u}+y_{u}-1)$ into refreshed context states, and loop 2 averages these indicators uniformly to detect any overlap.
```

> [!notation]
> - $T$ — the number of loops, as in [[A looped transformer composes n group elements in logarithmic depth]].
> - $J$ — the number of heads of the layer; the source writes it `H`.
> - $M$ — the domain size of the disjointness task; the source writes it `m`, and the wiki's $m$ is the width.
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples.
> - $\mathrm{Disj}$ — set disjointness, the task the theorem bounds; the source writes it `$\mathrm{Disj}_{m}$`.
> - $\mathrm{PC}$ — layered pointer chasing, the task of [[A frozen-KV looped transformer needs k loops for k-hop pointer chasing]]; the source writes it `$\mathrm{PC}_{k,m}$`.

## Proof

The source proves the theorem in Appendix E.11 from [[A frozen-KV looped transformer is a two-party communication protocol|Lemma 1]] and the two-party communication lower bound for set disjointness of Kalyanasundaram and Schnitger (1987): the two halves of the input are owned by the two parties, the frozen cache lets each side send only its $O(Jdp)$-bit partial sums per loop, and the task needs $\Omega(M)$ bits across the cut, so $TJdp=\Omega(M)$ and the loop count is linear in $M$ at fixed $J$, $d$ and `p`. For the upper bound, the source's two-loop standard construction runs in loop 1 each position pair the two halves' token at $u$ and write the indicator $x_u\wedge y_u$ into a refreshed context state, and in loop 2 the query position averages the indicators uniformly to detect any overlap.

## Remarks

- The bound is on total bandwidth, the second of the two bottlenecks the source witnesses: the pointer-chasing bound of [[A frozen-KV looped transformer needs k loops for k-hop pointer chasing]] counts rounds, and this one counts the bits the frozen cache lets cross the cut. These are the two bottlenecks the source calls orthogonal and witnesses in turn after Lemma 1 — the round-complexity bottleneck on $\mathrm{PC}_{M}$ and the bandwidth bottleneck on $\mathrm{Disj}_{M}$.
- The contrast with $\mathrm{LT}_{p}(2,1)$ is the point of the theorem: refreshing the context lets the two halves pair in parallel in one loop, which a frozen cache cannot do, so the same task costs linearly many loops one way and two the other.
- The theorem holds under [[Finite-precision state with order-independent softmax sums]]: the source says the lower bounds require bounded precision, since one infinite-precision scalar can encode arbitrarily many bits, and excludes non-associative rounding schemes (Limitations). It holds for every $J$ and $d$ and does not restrict data, target, initialization, objective or algorithm; the domain size $M$ enters the bound $T=\Omega(M/(Jdp))$, a statement about the sizes, not a restriction on the setup.
- The theorem is a lower bound for every model of the class, whatever the parameters, and says nothing about optimization: the source's Limitations section says its theorems characterize representational expressivity, not what training finds.
- The hybrid schedule of the source's Corollary 4 runs one initial LT loop, which pairs the halves in parallel, and then one frozen-KV loop that reads the answer out at $O(s)$ attention cost in the input length $s$: freezing keys and values after cross-token mixing loops shifts the communication cut, so the linear-in-$M$ loop count belongs to freezing before any cross-token mixing.