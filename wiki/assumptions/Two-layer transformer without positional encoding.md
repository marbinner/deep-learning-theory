---
type: assumption
summary: "A two-layer transformer with no positional encoding, trained in three head configurations with total embedding dimensions ceil(6D/h_i)h_i and a feed-forward hidden width of 16D."
axis: architecture
source: "[[yu2026infoflow]]"
locator: "Appendix C.4, Model"
architectures: ["[[Transformers]]"]
review: draft
---

The experiment of [[yu2026infoflow]] trains two-layer transformers with no positional encoding on a permutation-invariant target. For each value of the intrinsic dimension $D$, it uses three head configurations: $(D,D)$, $(D-1,D)$ and $(D,D-1)$ heads in the two layers. The total embedding dimension of layer $i$ is $E_i=\lceil 6D/h_i\rceil h_i$, a multiple of $h_i$, so the per-head dimension $\lceil 6D/h_i\rceil$ is $6$ when $h_i=D$ and otherwise varies with $D$ (for example $12,9,8,8,8$ for $h_i=D-1$ at $D=2,\dots,6$); the feed-forward hidden width is $16D$.

```quote
For each value of $D$,
we train two-layer Transformers with three head configurations:
$(h_{1},h_{2})=(D,D)$,
$(h_{1},h_{2})=(D-1,D)$,
and $(h_{1},h_{2})=(D,D-1)$.
The total embedding dimension is fixed at $E_{1}=\lceil\frac{6D}{h_{1}}\rceil h_{1},E_{2}=\lceil\frac{6D}{h_{2}}\rceil h_{2}$.
The feed-forward hidden width is $w_{1}=16D$.
No positional encoding is used,
consistent with the permutation-invariant nature of the target.
```

> [!notation]
> - $D$ — the intrinsic dimension of the target: the number of matrices in the sum defining the pairwise retrieval target.
> - $h$ — the number of heads of a multi-head attention layer.
> - $h_1$, $h_2$ — the numbers of heads of the first and second layer; the source writes them `h_1` and `h_2`.
> - $E$ — the total embedding dimension of a layer, $E_i$ for layer $i$; the source writes it `E_i`.

## Remarks

- The source does not state whether the experimental two-layer transformers use layer normalization or the exact activation; the general architecture is the one of Section 3, with residual connections and a two-layer feed-forward network between layers.
- The assumption fixes the architecture of one experiment; the condition on the target is [[Pairwise retrieval target]] and the condition on the training algorithm is [[Trained with AdamW and cosine annealing]].
