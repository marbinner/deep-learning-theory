---
type: result
summary: A transformer of constant width — two heads, head size 1, feed-forward width 4 — approximates every continuous permutation-equivariant sequence-to-sequence function with compact support, to any accuracy in the L_p distance over inputs.
rigor: proved
kind: theorem
provenance: published
source: "[[yun2020transformers]]"
locator: "Theorem 2"
assumes: ["[[Continuous permutation-equivariant target with compact support]]"]
independent-of: [data, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Let $f$ be a continuous permutation-equivariant sequence-to-sequence function with compact support, as in [[Continuous permutation-equivariant target with compact support]], and let $\varepsilon > 0$. Then there is a transformer network of two heads, head size $1$ and feed-forward width $4$ — numbers that do not depend on the sequence length or the embedding dimension — whose output is within $\varepsilon$ of $f$ in the $L_p$ distance $\mathsf{d}_p$ over inputs, for every $1 \leq p < \infty$. The head, head-size and width parameters of the network are constant in the sequence length $n$ and the embedding dimension $d$; the paper writes the class of such networks as `\mathcal{T}^{2,1,4}`.

```quote
The following result shows that a Transformer network with a constant number of heads $h$, head size $m$, and hidden layer of size $r$ can approximate any function in $\mathcal{F}_{\rm PE}$. [...] Let $1\leq p<\infty$ and $\epsilon>0$, then for any given $f\in\mathcal{F}_{\rm PE}$, there exists a Transformer network $g\in\mathcal{T}^{2,1,4}$, such that $\mathsf{d}_{p}(f,g)\leq\epsilon$.
```

## Proof

Theorem 2 of [[yun2020transformers]], proved in three steps (their Section 3.2 and Appendices B–C): approximate the target by a piece-wise constant function on a grid of cubes of side $\delta$, the mesh of the grid; approximate that by a modified transformer with hardmax attention and a three-piece piece-wise linear activation, of feed-forward width $1$ (their Proposition 4, whose proof uses the contextual mappings of Lemma 6); then approximate that modified network by one in `\mathcal{T}^{2,1,4}`, replacing hardmax by softmax and the three-piece activation by the width-4 feed-forward block.

## Remarks

- The statement says nothing about depth or parameter count beyond the constant widths: the paper's own construction needs a number of blocks of order $n(1/\delta)^{dn}/n!$ to reach accuracy $\delta$, exponential in the input dimension $d$ (Section 4.4), and argues that this order cannot be improved in the worst case.
- The result is about what the architecture can represent with the best weights; it says nothing about whether training finds those weights.
- The permutation-equivariance of the target is what makes the constant width possible: without it, positional encodings are needed, as the next theorem shows.
- The approximation is in $L_p$ over the inputs, an average over the domain, not a uniform bound on every input.

> [!notation]
> - $\varepsilon$ — the approximation accuracy the theorem reaches.
> - $\delta$ — the mesh of the grid the proof's construction works on, and the accuracy it reaches.
