---
type: conjecture
summary: "When the dimension is large enough, gradient descent on a one-layer attention layer converges in direction to the globally-optimal max-margin solution of the attention support vector machine. This is the source's conjecture."
provenance: published
source: "[[tarzanagh2023transformers]]"
locator: "Section 5.2"
status: open
uses: ["[[Implicit bias]]", "[[Maximum-margin classifier]]", "[[Attention support vector machine problem]]"]
architectures: ["[[Transformers]]"]
about: ["[[Implicit bias of gradient descent]]"]
review: draft
---

For a one-layer attention layer with a fixed linear head on separable data, gradient descent converges in direction to a locally-optimal max-margin direction of the [[Attention support vector machine problem]] (Att-SVM); which locally-optimal direction it reaches depends on the initialization. The source conjectures that, when the optimal indices are unique with strictly highest score per sequence and its Assumptions B.1 and D hold — all tokens are support vectors, and there is always an optimal support index — and for almost all datasets, gradient descent with a proper constant learning rate converges in direction to the globally-optimal solution $\hat W$ of (Att-SVM). The paper argues that overparameterization is what makes Assumption B.1 hold: the dimension $d$ large enough (the source posits $d \gtrsim (T+n)\log(T+n)$ for independent, isotropic tokens) ensures both the feasibility of (Att-SVM) and a benign landscape. What it proves toward the conjecture is Theorem 3 of the source: under its Assumptions A and B, the training loss has no stationary point and the iterates of gradient descent diverge in norm. What it reports is empirical: in its experiments the percentage of runs that converge to the globally-optimal direction grows with the dimension. The directions the theory rules out are only the locally-optimal ones — the source states that it does not provably exclude the existence of other directions — and the experiments show convergence to the globally-optimal direction becoming more common as $d$ grows.

> [!notation]
> - $\hat W$ — the solution of (Att-SVM) with the Frobenius norm objective.
> - $\bar{\mathcal{C}}_{\mu,R}$ — the set of parameters of norm at least $R$ that separate the optimal tokens from the rest with margin $\mu$.
> - $\mu$ — the margin that the parameters in the set $\bar{\mathcal{C}}_{\mu,R}$ achieve on the optimal tokens.
> - $T$ — the length of each input sequence.

```quote
Here, we present two new conditions for achieving global convergence towards the max-margin direction $\bm{W}^{\textsl{mm}}$ based on: (I) the initial gradient direction, and (II) over-parameterization. For the first case, we provide precise theoretical guarantees. For the second, we offer strong empirical evidence, supported by Theorem 3, and a formal conjecture described in Section 5.2.
```

## Evidence

- The evidence is the experiments of the source, figures 2 and 5: the percentage of gradient-descent runs that converge to the globally-optimal attention SVM solution rises with the dimension $d$, for both the attention-matrix and the key-query parameterization.
- What is ruled out is a stalled optimization: Theorem 3 of the source shows that under Assumption B the loss has no stationary point and the norm diverges, so the only way to fail is to reach a locally-optimal direction, which the experiments show becomes rarer as $d$ grows.
- The source states the conjecture for the general overparameterized case and does not prove it. Nothing in the wiki refutes it. Its conclusion is proved for self-attention under other, non-generic conditions: [[Gradient descent with a constant step on a self-attention layer with nearly orthogonal tokens converges to the global max-margin direction]].

## Remarks

- The conjecture is about the direction of the iterates of gradient descent on the attention weights alone, with the linear head fixed; it says nothing about a jointly trained head or about the learned function's accuracy.
- The setting is one-layer attention on separable data with unique optimal tokens; the source's own global-convergence theorem (Theorem 4) gives convergence under Assumption C — the initial gradient separates the optimal tokens — and the condition that all gradient-descent iterates remain within the margin set $\bar{\mathcal{C}}_{\mu,R}$ of parameters that separate the optimal tokens with margin $\mu$.
- For the self-attention case, [[vasudeva2024implicit]] prove the conclusion under other conditions: nearly orthogonal tokens, which large dimension gives in their Gaussian data model, and equal scores of the non-optimal tokens, with a small initialization in any direction. Gradient descent with a constant step size then converges in direction to the global max-margin solution: [[Gradient descent with a constant step on a self-attention layer with nearly orthogonal tokens converges to the global max-margin direction]]. Equal non-optimal scores are not generic, so this does not prove the conjecture for almost all datasets.
