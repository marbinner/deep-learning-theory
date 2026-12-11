---
type: result
summary: A one-layer transformer block looped ceil(log2 n) times computes the product of n elements of any finite group, matching the best known depth upper bound for non-looped transformers.
rigor: proved
kind: theorem
provenance: published
source: "[[saunshi2025]]"
locator: "Theorem 5.1"
assumes: ["[[Constant-precision state]]", "[[Unbounded computation time]]"]
independent-of: [data, target, initialization, objective, algorithm]
shows: ["[[Turing-machine simulation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let $G$ be a finite group and $N$ a positive integer. Then there is a looped transformer that computes the product $g_1 \circ \cdots \circ g_N$ of any $N$ elements of $G$: it is a single transformer block of one layer, looped $T = \lceil \log_2 N \rceil$ times, with vocabulary $G \cup \{\#\}$, embedding size $3(\lceil \log_2 |G| \rceil + \lceil \log_2 N + 1 \rceil)$, hidden dimensions $|G|^2 + 6\lceil \log_2 |G| \rceil$ for the feed-forward network and $\lceil \log_2 N \rceil$ for attention, and two attention heads; the source's Theorem 5.1 states this for constant-precision transformers. The depth of the computation is logarithmic in $N$, which the source says matches the depth upper bound proved for non-looped transformers and comes close to the super-constant lower bound proved there; the looped construction uses one shared block instead of a different attention matrix per layer.

> [!notation]
> - $G$ — the finite group whose elements are composed; the source writes it `G`.
> - $N$ — the number of group elements composed, and also the number of tokens of the input; the source writes it `n`, and `n` is the number of training examples throughout this wiki.
> - $T$ — the number of loops of the transformer block; the source writes it `T`.
> - $g_i$ — the $i$-th group element of the input; the source writes it `g_i`.
> - $E$, $F$ and $A$ — the embedding size and the hidden dimensions of the feed-forward network and of attention; the source writes them `d`, `d_FF` and `d_ATTN`, and `d` is the input dimension throughout this wiki.

The group operation is written `∘` in the source; the statement uses it as an ordinary symbol for the product in $G$.

```quote
Theorem 5.1. For any finite group $G$ and every $n\in\mathbb{N}^{+}$, there exists a constant-precision looped transformer $\mathsf{TF}_{\theta,T}$ computing the composition of $n$ elements from $G$ with a $1$-layer transformer block, $T=\lceil\log_{2}n\rceil$ loops, $G\cup\{\#\}$ being the vocabulary, $d=3\left(\lceil\log_{2}|G|\rceil+\lceil\log_{2}n+1\rceil\right)$ embedding size, $d_{\mathsf{FF}}=|G|^{2}+6\lceil\log_{2}|G|\rceil$ hidden dimension in MLP, $d_{\mathsf{ATTN}}=\lceil\log_{2}n\rceil$ hidden attention dimension, and $2$ attention heads. More specifically, for any $g_{1},\ldots,g_{n}\in G$, $\mathsf{TF}_{\theta}(\#,g_{1},\ldots,g_{n})=g_{1}\circ\cdots\circ g_{n}$.
```

## Proof

The source proves the theorem in Appendix B.2.2. The construction is a parallel reduction: each loop pairs up the elements still apart and replaces each pair by its product, so the number of elements that are not yet combined halves at every loop, and after $\lceil \log_2 N \rceil$ loops a single element stands for the whole product; the correctness follows from associativity by induction, and the group elements are embedded as sign vectors in $\{-1,1\}^{\lceil \log_2 |G| \rceil}$ with the dummy token `#` identified with the identity of $G$.

## Remarks

- The construction is explicit weights, not a training procedure: it says what some parameters compute, not what training finds. The source's own experiments (Section 2) train looped models on $n$-ary addition and report that a depth-$k$ model looped $L$ times nearly matches the iso-flop depth-$kL$ non-looped baseline.
- The source attributes the matching depth bound to Liu et al. (2022), "Transformers learn shortcuts to automata" (arXiv:2210.10749), which has no note in this wiki; the wiki's `liu2022towards` is a different paper by a different first author, so the comparison is reported here as the source's statement, not linked.
- The source states the theorem for constant-precision transformers: the parameters are fixed-point numbers of a constant precision $s$ and every binary operation of the forward pass rounds to the closest representable number (Section 5.1, following Li et al. 2024). The condition [[Constant-precision state]] records that setting, and [[Constant-precision state]] `implies` [[Bounded-precision state]]: a constant number of bits satisfies the $O(\log n)$ bound, though the two conditions are stated differently and are not the same claim.
- The source writes the number of loops `T`; the wiki reserves $T$ for the maximum training length in [[Training on shorter sequences than the test sequences]], but this note uses no training length, so $T$ here is the number of loops, as in the source.
- The result is about depth, not about parameters: looping does not reduce the width below the one the construction needs, and the source says its construction is "very close to the super constant lower bound" proved there.
- The construction needs a dummy token `#` prepended to the input; the theorem states the output on the input $(\#, g_1, \ldots, g_N)$.
