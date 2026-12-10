---
type: result
summary: With trainable positional encodings added to the input, a transformer of constant width approximates every continuous sequence-to-sequence function on a compact domain, removing the permutation-equivariance restriction.
rigor: proved
kind: theorem
provenance: published
source: "[[yun2020transformers]]"
locator: "Theorem 3"
assumes: ["[[Continuous target on a compact domain]]"]
independent-of: [data, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Let $f$ be a continuous sequence-to-sequence function on a compact domain of $\mathbb{R}^{d\times n}$, as in [[Continuous target on a compact domain]], and let $\varepsilon > 0$. Then there is a transformer of two heads, head size $1$ and feed-forward width $4$, with trainable positional encodings added to the input, whose output is within $\varepsilon$ of $f$ in the $L_p$ distance $\mathsf{d}_p$ over inputs, for every $1 \leq p < \infty$. The positional encodings are a matrix in $\mathbb{R}^{d\times n}$ added to the input before the first layer; trainable, they break the permutation equivariance that a bare transformer block has, and with them the restriction to permutation-equivariant targets is lifted.

```quote
Here we show that if ${\bm{E}}$ is trainable, these positional encodings are sufficient to remove the permutation equivariance restriction of the Transformers. [...] Let $1\leq p<\infty$ and $\epsilon>0$, then for any given $f\in\mathcal{F}_{\rm CD}$, there exists a Transformer network $g\in\mathcal{T}^{2,1,4}_{\rm P}$ such that we have $\mathsf{d}_{p}(f,g)\leq\epsilon$.
```

## Proof

Theorem 3 of [[yun2020transformers]], proved in their Appendix C as a modification of the proof of Theorem 2: the piece-wise constant approximation and the contextual mappings of Lemma 6 carry over, and the positional encodings let the feed-forward layers tell the positions of the tokens apart, so the construction covers targets that are not permutation equivariant.

## Remarks

- As for [[A constant-width transformer approximates every continuous permutation-equivariant sequence-to-sequence function]], the statement bounds what is representable, not what training finds: the construction needs a number of blocks of order $n(1/\delta)^{dn}$ for accuracy $\delta$ (Section 4.4), without the $1/n!$ saving that permutation equivariance gives.
- The target is now an arbitrary continuous map on a compact domain, at the cost of restricting the domain to be compact; the previous theorem allowed the whole space but required equivariance and compact support.
- The positional encodings are trainable parameters of the network; the theorem does not say they are learned by any particular optimizer.

> [!notation]
> - $\varepsilon$ — the approximation accuracy the theorem reaches.
> - $\delta$ — the mesh of the grid the proof's construction works on, and the accuracy it reaches.
