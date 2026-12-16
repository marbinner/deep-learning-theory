---
type: paper
title: "Inductive Biases and Variable Creation in Self-Attention Mechanisms"
authors: [Benjamin L. Edelman, Surbhi Goel, Sham Kakade, Cyril Zhang]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning (ICML 2022), PMLR 162, pp. 5793--5831"
arxiv: "2110.10090"
summary: Proves covering-number bounds for bounded-norm transformer heads and multi-layer transformers that depend logarithmically on context length, and shows they can represent sparse functions of the context.
review: draft
---

## What it shows

- Gives a covering-number bound for a general attention head in terms of the covering numbers of its scoring and input maps, with the context length entering only through the number of token examples to cover (Theorem 4.2).
- For a Transformer self-attention head with bounded weight norms and a bounded per-token input norm, bounds its $\ell_\infty$ log-covering number by a term that depends on the context length $T$ only through $\log(nT)$ (Corollary 4.5).
- Extends this to an $L$-layer transformer block with layer normalization and bounded spectral and $(2,1)$ weight norms: the log-covering number scales as $(C_2\kappa)^{O(L)}$ (the source writes `(C_2 L_\sigma)^{O(L)}`), times a quadratic-inverse-accuracy factor and $\log(dnT)$ (Theorem 4.7).
- Shows that the pseudo-dimension of unbounded Transformer self-attention heads with embedding dimension $d=3$ is at least $\lfloor\log T\rfloor$ (Proposition 4.4).
- Shows that bounded-norm Transformer blocks can represent $s$-sparse Boolean functions of $T$ inputs with weight norms scaling as $2^{O(s)}$ or polynomially in $s$ for symmetric functions (Proposition 5.1 and Appendix B).
- Reports synthetic experiments in which the sample size needed to learn a $3$-sparse conjunction grows logarithmically with the context length $T$ (Section 6 and Figure 2).

> [!notation]
> - $T$ — the context length: the number of tokens in one input sequence.
> - $s$ — the number of nonzero entries of the sparse Boolean function represented.
> - $C_2$ — the bound on the spectral norms of the layer weight matrices; the source writes `C_2`.
> - $\kappa$ — the Lipschitz constant of the activation; the source writes `L_\sigma`.

## Limits

The capacity bounds are uniform covering-number bounds for bounded-norm classes; they do not assert that training finds the sparse solutions whose existence the representational results construct. The experiments train one-layer Transformers on Boolean sparse conjunctions and observe the scaling predicted by the theory, but the paper says training near the statistical threshold is unstable and requires many restarts (Section 6 and Appendix C.1). The paper also says its analysis does not explain how gradient-based training learns sparse parities, which it observes experimentally but does not account for theoretically (Section 6 and Section 7).
