---
type: result
summary: For one self-attention layer with a fixed linear head on nearly orthogonal tokens, gradient descent with a small constant step converges in direction to the global solution of the attention SVM from any initial direction.
rigor: proved
kind: theorem
provenance: published
source: "[[vasudeva2024implicit]]"
locator: "Theorem 6"
assumes: ["[[Nearly-orthogonal tokens]]", "[[Equal non-optimal token scores]]", "[[One self-attention layer with a fixed linear head]]", "[[Small Gaussian initialization of the key-query matrix]]", "[[Exponential loss]]", "[[No explicit regularization]]", "[[Gradient descent (definition)]]", "[[Infinite training time]]"]
uses: ["[[Attention support vector machine problem]]", "[[Maximum-margin classifier]]"]
shows: ["[[Implicit bias]]"]
supports: ["[[Large dimension makes gradient descent on attention globally optimal]]"]
architectures: ["[[Transformers]]"]
about: ["[[Implicit bias of gradient descent]]", "[[Implicit bias beyond homogeneous models]]"]
review: draft
---

Train [[One self-attention layer with a fixed linear head|one self-attention layer with a fixed linear head]] for binary classification by [[Gradient descent (definition)|gradient descent]] with a constant step size below a bound, on the [[Exponential loss|exponential loss]] [[No explicit regularization|without a penalty]]. The data are [[Nearly-orthogonal tokens|nearly orthogonal tokens]] whose [[Equal non-optimal token scores|non-optimal tokens have equal scores]] in each sequence, and the key-query matrix starts from a [[Small Gaussian initialization of the key-query matrix|small Gaussian initialization]] in any direction. Then, as training goes on, the key-query matrix converges in direction to $\overline{W}_{\mathrm{mm}}$, the direction of the solution of the [[Attention support vector machine problem|attention support vector machine problem]] that selects the optimal token of every sequence. That is the globally optimal direction, not a locally optimal one.

Quantitatively, for every $\varepsilon > 0$, once the norm of the key-query matrix $W_t$ after $t$ steps is above a threshold that depends on $\varepsilon$,

$$\left\langle \overline{W}_t, \overline{W}_{\mathrm{mm}} \right\rangle \;\ge\; 1 - \varepsilon - \frac{C_\varepsilon}{\lVert W_t \rVert},$$

The source reads this as convergence in direction to $\overline{W}_{\mathrm{mm}}$.

> [!notation]
> - $\overline{W}_t$ — the key-query matrix after $t$ steps, normalized to unit norm.
> - $\overline{W}_{\mathrm{mm}}$ — the solution of the attention support vector machine problem for the optimal tokens, normalized to unit norm.
> - $\varepsilon$ — the tolerance on the alignment.
> - $C_\varepsilon$ — a constant that depends on the step size, the data and $\varepsilon$.

```quote
Under the conditions of Lemma 2 and Assumptions 1 and 2, using the standard GD updates with $\eta\leq\frac{\log(2\mathrm{T}-1)}{B^{4}\zeta}$, for any $t\geq t_{\epsilon}$ such that $\lVert\bm{W}_{t}\rVert\geq R_{\epsilon}\,\vee\,1/2$,
```

## Proof

The source proves it in its Appendix, in three steps.

1. Throughout training, the softmax weight of the optimal token of every sequence stays at least the minimum of its weight at initialization and $1/T$, and a small Gaussian initialization puts that weight at initialization above $1/(kT)$ for some $k > 1$. The source shows this for normalized gradient descent (its Lemma 3) and extends it to plain gradient descent with a step size below its bound.
2. Once the norm of $W_t$ is above a threshold that depends on $\varepsilon$, the negative gradient at $W_t$ is more correlated with $\overline{W}_{\mathrm{mm}}$ than with $\overline{W}_t$, up to $\varepsilon$ (its Lemma 7, which uses near orthogonality and equal non-optimal scores).
3. The rest is the proof of Theorem 4 of [[tarzanagh2023transformers]]. In the source's words, the theorem shows that GD "with constant step size" also "converges globally" to the max-margin solution under the conditions of its Theorem 1.

## Remarks

- The source writes the max-margin solution as `W_mm` and the tolerance as `ε`; the wiki's [[Gradient descent on a self-attention layer converges in direction with an explicit rate|note on its Theorem 1]] writes the normalized directions as here. Its constants `B`, `ζ`, `t_ε` and `R_ε` depend on the token norms, the scores and the tolerance.
- This is the conclusion of the conjecture [[Large dimension makes gradient descent on attention globally optimal]], proved under other conditions. The conjecture asks for its Assumptions B.1 and D and expects them to hold in large dimension for almost all datasets. Here near orthogonality is what large dimension gives: in the source's Gaussian data model the tokens are nearly orthogonal with high probability once $d$ is of order $n^2 T^2$ up to logarithms (its Example 1). But equal non-optimal scores are not generic. The result does not say whether its conditions imply those of the conjecture.
- Plain gradient descent here converges without a rate. Normalized gradient descent, under the same conditions, converges with a rate: [[Gradient descent on a self-attention layer converges in direction with an explicit rate]].
- On [[Implicit bias beyond homogeneous models]]: for a one-layer self-attention layer with a fixed linear head trained by constant-step gradient descent with no explicit regularization, under nearly orthogonal tokens, equal non-optimal token scores and a small Gaussian initialization, the key-query matrix converges in direction to the globally optimal solution of the attention support vector machine problem.
