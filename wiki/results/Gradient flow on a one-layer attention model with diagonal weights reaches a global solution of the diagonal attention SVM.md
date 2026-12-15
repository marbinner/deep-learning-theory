---
type: result
summary: "For a one-layer softmax attention model with diagonal key and query weights, gradient flow on the exponential loss has a limit direction that is a global solution of the diagonal attention SVM, assuming the limit exists."
rigor: proved
kind: theorem
provenance: published
source: "[[sheen2024implicit]]"
locator: "Theorem 4.1"
assumes: ["[[Equal non-optimal token scores]]", "[[Small initial loss on the attention layer]]", "[[Zero directional bias in the diagonal key-query initialization]]", "[[Exponential loss]]", "[[Gradient flow (definition)]]", "[[No explicit regularization]]", "[[Infinite training time]]"]
independent-of: [target, architecture]
uses: ["[[Attention support vector machine problem]]"]
shows: ["[[Implicit bias]]"]
supports: ["[[Large dimension makes gradient descent on attention globally optimal]]"]
architectures: ["[[Transformers]]"]
about: ["[[Implicit bias of gradient descent]]"]
review: draft
---

Train a one-layer softmax attention model with a fixed linear prediction head, its key and query matrices diagonal, by [[Gradient flow (definition)|gradient flow]] on the [[Exponential loss|exponential loss]] [[No explicit regularization|without a penalty]]. The data meet the [[Equal non-optimal token scores]] condition, the loss at the initialization is small ([[Small initial loss on the attention layer]]), and the diagonal entries of the key and query start from an initialization with no directional bias (the source's condition (13)); the source states the result for the expansion dimension at least the input dimension. Then the norm of the key-query product diverges (the source's Lemma 4.2), and if the limit of the margin-normalized direction exists, that limit is a global solution of the diagonal attention SVM problem: the nuclear-norm problem of the diagonal key-query product that separates the optimal token of every sequence from the rest by a margin of one. The empirical loss falls to its infimum along the way. The separability of [[Token-separating data]] is the setting of the source's problem — the source states it once, at its Assumption 1, as the separability assumption of the paper — and is not among the hypotheses of Theorem 4.1.

Its Theorem 4.1 reads the limit as the diagonal matrix of the limit direction of the normalized key-query product. The problem it solves is the source's diagonal attention SVM: the nuclear-norm problem on diagonal key-query products that separate the optimal token of every sequence from the rest by a margin of one; the source states that when the expansion dimension is at least the input dimension this problem can be expressed as a vector-form $\ell_1$-support-vector-machine problem (its equations ($W_\star^{\mathrm{diag}}$-SVM) and ($\ell_1$-SVM)), and says so again after Theorem 4.1.

```quote
Suppose $d_{e}\geq d$, and consider the gradient flow dynamics of $\xi_{k}(t)\in\mathbb{R}^{d}$ and $\xi_{q}(t)\in\mathbb{R}^{d}$ in (10) with initialization satisfying (13). Under Assumptions 2 and 3, suppose the limit $\widehat{\beta}^{\infty}:=\lim_{t\to\infty}\widehat{\beta}(t)$ exists. Let $K(t)=\mathrm{diag}(\xi_{k}(t))$ and $Q(t)=\mathrm{diag}(\xi_{q}(t))$, correspondingly $W(t)=\mathrm{diag}(\beta(t))$. Then $\widehat{W}^{\infty}=\mathrm{diag}(\widehat{\beta}^{\infty})$ is a global solution of ( ⁢ W ∗ diag - SVM ).
```

## Proof

The source proves it in its Appendix A.5, in three steps.

1. Under the equal-scores condition and the initialization condition (13), the norm of the key-query product diverges (its Lemma 4.2), so the flow does not converge to a finite point and the margin-normalized direction is the object of interest.
2. Under the small initial loss condition, the empirical loss decreases over time and converges to the infimum $\mathcal{L}^\star$; the normalized direction stays feasible for the SVM problem from some time on.
3. The Karush–Kuhn–Tucker conditions of the nuclear-norm problem follow in the limit, which makes the limit a global solution.

## Remarks

- The result is conditional on the existence of the limit of the margin-normalized direction, which the source assumes and does not prove; it proves only that the norm diverges.
- The parameterization is key and query trained separately, with the nuclear norm of their product as the implicit bias, and the weights are diagonal; this is not the parameterization of [[Large dimension makes gradient descent on attention globally optimal]], which trains the combined attention weights with gradient descent at a constant step.
- The data conditions are strong: the source states [[Equal non-optimal token scores]] for ease of presentation and says it can be relaxed to small perturbations of the non-optimal scores, and the initialization condition (13) fixes the starting point by two equations rather than drawing it at random.
- This is evidence for [[Large dimension makes gradient descent on attention globally optimal]]: the conclusion is proved here for the separate key-query parameterization with gradient flow, which is not the setting of the conjecture — the conjecture is about gradient descent at a constant step on the combined attention weights. The source does not compare its conditions with the conjecture's, and it does not cover gradient descent at a constant step.