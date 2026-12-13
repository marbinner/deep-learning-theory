---
type: assumption
summary: "The product of the loops, heads, width and precision bits grows slower than the domain size over the square of the hops, minus the hops times the log of the domain."
axis: regime
source: "[[xie2026expressivity]]"
locator: "Theorem 4"
review: draft
---

The sizes of a frozen-KV looped transformer that computes $k$-hop layered pointer chasing are in the regime of the source's Theorem 4: with $T$ loops, $J$ heads, width $d$ and `p` bits per coordinate, over a domain of size $M$, the product $TJdp=o(M/k^{2}-k\log M)$. The theorem states this inequality as its hypothesis — in its words, $THdp=o(m/k^{2}-k\log m)$ — and the source's Limitations section treats it as the theorem's own condition, saying it requires impractically large domains $M$ for neural training.

```quote
Theorem 4. For $THdp=o(m/k^{2}-k\log m)$, if ${\color[rgb]{0.7227,0.2617,0.1055}\textup{{PC}}}_{k,m}\in{\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}_{p}(T,H,d)$, then $T\geq k$. [...] Theorem 4's asymptotic regime $THdp=o(m/k^{2}-k\log m)$ requires impractically large domains $m$ for neural training, so our controlled sweeps test the learned hop transitions at tractable size ($m{=}10$).
```

> [!notation]
> - $T$ — the number of loops, as in [[A looped transformer composes n group elements in logarithmic depth]].
> - $J$ — the number of heads of the layer; the source writes it `H`.
> - $M$ — the domain size of the pointer-chasing task; the source writes it `m`, and the wiki's $m$ is the width.
> - $\mathrm{PC}$ — layered pointer chasing, the task the condition restricts; the source writes it `$\mathrm{PC}_{k,m}$`.

## Remarks

- The condition is on the proportion of the sizes $T$, $J$, $d$, `p`, $k$ and $M$: it says the product of the model sizes grows slower than the right-hand side, which is what puts the communication protocol of [[A frozen-KV looped transformer is a two-party communication protocol|Lemma 1]] inside the range where the $(k{-}1)$-round lower bound of Nisan and Wigderson 1991 applies.
- The source's Limitations section says the inequality requires impractically large domains $M$ for neural training, and its controlled sweeps test the hop transition at $M=10$ instead.
- This condition holds on its own for the task; it is not a condition on the data, the target, the initialization, the objective or the algorithm, and [[A frozen-KV looped transformer needs k loops for k-hop pointer chasing|Theorem 4]] is the statement that uses it.