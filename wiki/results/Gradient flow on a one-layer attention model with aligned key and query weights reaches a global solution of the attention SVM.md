---
type: result
summary: "For a one-layer attention model with aligned key and query weights on structured data, gradient flow on the exponential loss has a limit that is a global optimal solution of the attention SVM."
rigor: proved
kind: theorem
provenance: published
source: "[[sheen2024implicit]]"
locator: "Theorem 5.1"
assumes: ["[[Equal non-optimal token scores]]", "[[Small initial loss on the attention layer]]", "[[Structured attention classification data]]", "[[Aligned key-query initialization]]", "[[Zero directional bias in the diagonal key-query initialization]]", "[[Exponential loss]]", "[[Gradient flow (definition)]]", "[[No explicit regularization]]", "[[Infinite training time]]"]
independent-of: [target, architecture]
uses: ["[[Attention support vector machine problem]]"]
shows: ["[[Implicit bias]]"]
supports: ["[[Large dimension makes gradient descent on attention globally optimal]]"]
architectures: ["[[Transformers]]"]
about: ["[[Implicit bias of gradient descent]]"]
review: draft
---

Train a one-layer softmax attention model with a fixed linear prediction head, its key and query matrices general, by [[Gradient flow (definition)|gradient flow]] on the [[Exponential loss|exponential loss]] [[No explicit regularization|without a penalty]]. The data meet the [[Equal non-optimal token scores]] and [[Structured attention classification data]] conditions, the loss at the initialization is small ([[Small initial loss on the attention layer]]), and the key and query matrices start from an [[Aligned key-query initialization|aligned initialization]] (the source's Definition 5.1), which the flow preserves (its Lemma 5.1); the diagonal parameters of the alignment start with no directional bias and with a fixed sum of squares ([[Zero directional bias in the diagonal key-query initialization]], the source's condition (13)); the source states the result for the expansion dimension at least the input dimension. Then, in the coordinates of the alignment the norm of the key-query product diverges — the source proves the divergence only for the diagonal case, its Lemma 4.2 — and if the limit of the margin-normalized direction exists, that limit is a global optimal solution of the attention SVM problem: the nuclear-norm problem that separates the optimal token of every sequence from the rest by a margin of one. The source states that, as in the diagonal case, the empirical loss achieved by the gradient flow converges to the global infimum value. The separability of [[Token-separating data]] is the setting of the source's problem — the source states it once, at its Assumption 1, as the separability assumption of the paper — and is not among the hypotheses of Theorem 5.1.

Its Theorem 5.1 reads the limit as the product of the orthogonal matrices of the alignment property (the source's equation (20), which this note's [[Aligned key-query initialization]] writes as $A$ and $N$), whose columns are the normalized optimal tokens and the normalized queries of the data, with the diagonal of the limit direction of the normalized key-query product.

```quote
Under Assumptions 2, 3, and 4, suppose that the limit $\widehat{W}^{\infty}\triangleq\lim_{t\rightarrow\infty}\widehat{W}(t)$ exists. Assume that the initialization of the gradient flow satisfies the alignment property with respect to $\{(X_{i},z_{i},y_{i})\}_{i=1}^{n}$ in the sense of Definition 5.1, that is, [...] where $d_{e}\geq d$. Let $\Lambda_{K}(t)=\mathrm{diag}(\xi_{k}(t))$, $\Lambda_{Q}(t)=\mathrm{diag}(\xi_{q}(t))$ and $\beta(t)=\xi_{k}(t)\odot\xi_{q}(t)$ such that $(\xi_{k}(0),\xi_{q}(0))$ satisfy (13). Then, the gradient flow limit $\widehat{W}^{\infty}=U_{K}\mathrm{diag}(\widehat{\beta}^{\infty})U_{Q}^{\top}$ is a global optimal solution of ( ⁢ W ∗ - SVM ).
```

## Proof

The source proves it in its Appendix A.7. The alignment property fixes the factors $A$, $N$ and $V$ of the two matrices along the flow (its Lemma 5.1), which reduces the dynamics to the diagonal case; the rest follows the proof of [[Gradient flow on a one-layer attention model with diagonal weights reaches a global solution of the diagonal attention SVM|Theorem 4.1]], with the Karush–Kuhn–Tucker conditions of the nuclear-norm problem verified in the limit.

## Remarks

- The result is conditional on the existence of the limit of the margin-normalized direction, which the source assumes and does not prove; the divergence of the norm it uses is proved only for the diagonal dynamics, its Lemma 4.2.
- The data conditions are exact: the [[Structured attention classification data]] condition requires the optimal tokens and queries of different sequences to be exactly orthogonal, each query parallel to its optimal token, and the non-optimal tokens to pair up along the optimal token. (The writer's reading: exact equalities of this kind hold for a random data set with probability zero, but the source does not say so.) The [[Aligned key-query initialization]] condition fixes the starting matrices by a decomposition built from the data, not by a random draw.
- This is evidence for [[Large dimension makes gradient descent on attention globally optimal]]: the conclusion is proved here for the separate key-query parameterization with gradient flow, which is not the setting of the conjecture — the conjecture is about gradient descent at a constant step on the combined attention weights. The source does not compare its conditions with the conjecture's, and it does not cover gradient descent at a constant step.