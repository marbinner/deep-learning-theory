---
type: result
summary: A learner that fits causal transformers exactly on all inputs up to half their context with a nearly minimal regularizer length-generalizes on a target exactly when a periodic and local Limit Transformer expresses it.
rigor: proved
kind: theorem
provenance: published
source: "[[huang2025formal]]"
locator: "Theorem 7"
assumes: ["[[Algorithmic reasoning tasks]]", "[[Causal transformer whose positional products are translation-invariant]]", "[[Norm-based regularizer of a transformer]]", "[[Exact fit on all shorter inputs with a nearly minimal regularizer]]", "[[Training on shorter sequences than the test sequences]]"]
independent-of: [initialization]
uses: ["[[Limit Transformer (definition)]]"]
shows: ["[[Length generalization (definition)]]"]
supports: ["[[RASP generalization conjecture]]"]
architectures: ["[[Transformers]]"]
about: ["[[Length generalization]]"]
review: draft
---

Take a target function on strings of a finite alphabet, an [[Algorithmic reasoning tasks|algorithmic task]] that maps each input to the next-token outputs at every position. For each context length $n$, let a learner [[Exact fit on all shorter inputs with a nearly minimal regularizer|fit it exactly on every input up to length $n/2$]]. It fits with a [[Causal transformer whose positional products are translation-invariant|causal transformer whose positional products are translation-invariant]], choosing one whose [[Norm-based regularizer of a transformer|norm-based regularizer]] is nearly minimal, and [[Training on shorter sequences than the test sequences|is tested on longer inputs]]. Then the following are equivalent:

1. The target is expressible by a [[Limit Transformer (definition)|Limit Transformer]] that is Periodic and Local.
2. The regularizer of the chosen transformers stays bounded as $n$ grows, and from some context length on, every chosen transformer reproduces the target on all inputs up to its full context length $n$, twice the length it was fitted on.

So under this learner, length generalization happens exactly for the targets that a Limit Transformer with restricted use of positions computes at every length.

```quote
Let $f\in\mathcal{F}(\Sigma)$. Then the following are equivalent: [...] $f$ is expressible by a Limit Transformer satisfying Periodic and Local. [...] (Guaranteed Length Generalization) Applying the Inference Procedure from Definition 6 to $f$ generates a sequence $T_{1},T_{2},\dots$ with $\sup_{n=1,2,3,\dots}{\mathcal{R}}(T_{n})<\infty$, for which there is some $N_{0}$ such that, for all $m>N_{0}$, $T_{m}$ matches $f$ on all inputs of any length $k\leq m$.
```

## Proof

The source proves it in its Appendix B.1 from a compactness property. Any sequence of transformers with growing context and bounded regularizer has a subsequence whose behaviour on inputs of every length is summarized by a single Limit Transformer.

- From 1 to 2: the regularizer of the chosen transformers stays bounded, since the target's Limit Transformer gives transformers of bounded regularizer that fit it. Periodic and Local keep the parameters that concern positions finite in number, so a bounded regularizer leaves finitely many candidate algorithms. A subsequence that failed to length-generalize would need attention products between far-apart positions that grow with the length. The last term of the regularizer penalizes those products, so such a subsequence would eventually cost more than one that avoids them. Every wrong algorithm is ruled out at some length, and after that only correct ones are chosen.
- From 2 to 1: the compactness property gives a Limit Transformer from the chosen sequence. The penalty on attention products makes it Local, and the bounds on the feed-forward and value matrices let its positional encodings be taken periodic.

## Remarks

- The source reads its results as a formalization of the [[RASP generalization conjecture]]: "Our results can be viewed as formalizing the RASP-L Conjecture (Zhou et al., 2024a)." A Limit Transformer that is Periodic and Local and has a bounded regularizer plays the part of a short RASP-L program, which covers realizability and simplicity. Fitting every input up to a length that grows without bound plays the part of diversity. The source shows that every program of C-RASP with periodic and local positional relations is such a Limit Transformer (its Theorem 9), and that copying arbitrary strings and adding numbers of many digits are not (its Corollary 13).
- The learner is idealized. It fits every input up to the training length exactly, and it minimizes a regularizer that standard training does not use, instead of running gradient descent from an initialization. So the result supports the conjecture for this learner, and says nothing directly about transformers trained by gradient descent. The source's experiments with AdamW agree with its predictions on its suite of tasks.
- The source writes the target as `f`, the context length as `n` and the chosen transformers as `T_n`.
