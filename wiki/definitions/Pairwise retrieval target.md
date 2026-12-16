---
type: definition
kind: object
axis: target
summary: "The permutation-invariant target that sums, over D matrices, the maximum quadratic form of two tokens in a sequence."
source: "[[yu2026infoflow]]"
locator: "Section 6.1, Eq. (6); Appendix C.4, Eq. (58)"
review: draft
---

The **pairwise retrieval target** of [[yu2026infoflow]] is the permutation-invariant function of a token sequence $x(1),\dots,x(T)$ in $\mathbb{R}^d$ defined by

$$F(x(1),\dots,x(T)) = \sum_{i=1}^{D} \max_{1\le u,u'\le T} x(u)^\top A_i x(u'),$$

where $A_1,\dots,A_D\in\mathbb{R}^{d\times d}$ are distinct matrices. In the experiments of the source the matrices are randomly generated and fixed throughout training, and $D$ is called the intrinsic dimension of the target (Section 6.1 and Appendix C.4).

```quote
We consider the permutation-invariant target

$$F(X_{T})=\sum_{i=1}^{D}\max_{1\leq s,t\leq T}x(s)^{\top}A_{i}x(t),$$

(6)

where $A_{i}\in\mathbb{R}^{d\times d}$ are distinct matrices.
```

> [!notation]
> - $F$ — the pairwise retrieval target: the function this note defines.
> - $T$ — the length of the input sequence; the source writes it `T`, which this wiki gives to the number of loops of a looped transformer.
> - $D$ — the intrinsic dimension of the target: the number of matrices in the sum defining the pairwise retrieval target.
> - $A_i$ — the $i$-th matrix of the target, in $\mathbb{R}^{d\times d}$.
> - $u$ — an index over the sequence positions in the inner maximum.

## Remarks

- The target is invariant under permutations of the token positions because the inner maximum ranges over all ordered pairs of positions.
- In the source's classification of targets, it has Dimension of Comparison $2$ and Order of Comparison $2$ (Proposition 1 and Appendix B.1), unlike the generalized $D$-retrieval targets of [[yu2025effect]], whose Dimension and Order of Comparison are $1$.
- The source writes the sequence of tokens as `X_T` and the two positions in the inner maximum as `s,t`; this note writes the tokens out explicitly because $X$ is the training-input matrix in the notation of the wiki, writes the two positions as $u,u'$ because the source's `s` is the head count of the one-layer result, and writes the second position as $u'$ because $t$ is training time.
