---
type: paper
title: "Kinetic theory for Transformers and the lost-in-the-middle phenomenon"
authors:
  - Mitia Duerinckx
  - Borjan Geshkovski
  - Stefano Rossi
year: 2026
venue: arXiv preprint
arxiv: "2605.09213"
summary: Proves in a causal self-attention particle model on a circle with an ALiBi positional factor that the retrieval profile is U-shaped, with primacy from causal amplification and recency from positional bias.
review: draft
---

## What it shows

- Studies a minimal causal self-attention dynamics of token angles on the one-dimensional torus with an exponential cosine interaction kernel and an ALiBi positional factor, with the final token decoding the nearest codeword; it is a toy model for decoder transformers, not a full transformer (Section 1, Eqs. (1.1)–(1.3) and (1.30)).
- Proves a quantitative mean-field limit and a next-order characterization of correlations: the dependence of the average retrieval accuracy on the source position is invisible at mean-field order and first appears through cross-correlations of order the inverse number of tokens, which satisfy a Volterra–Hardy equation (Theorems 1.1 and 1.2, Section 1.1).
- For independent uniformly distributed initial tokens, a positive ALiBi scale and the paper's explicit small-time condition, proves that the leading soft-accuracy correction is infinite as the source position approaches the start, increases at the end, and has a unique global minimum in the interior, so it is U-shaped (Theorem 1.3).
- Attributes primacy to cumulative causal amplification of early positions and recency to the positional bias favoring recent sources, and states that neither mechanism alone predicts the existence, location or uniqueness of the interior minimum, which emerges from their interaction in the correlation dynamics (Section 1.1).
- Reports extensions to general smooth interaction kernels, general causal positional weights (with U-shape uniqueness needing further structural assumptions), near-deterministic initial data, and numerical evidence that the U-shaped profile persists for random near-identity matrices in dimension greater than two (Sections 1.2 and 7.1).

## Limits

The proved theorem is for a one-dimensional particle model with a scalar ALiBi positional factor, identity query/key/value matrices and independently uniformly distributed tokens; it is not a trained language model and the tokens are not relevant and distracting documents. The full causal self-attention model with learned matrices is left for future work, as are RoPE-type positional encodings, which enter the interaction phase rather than a scalar causal kernel. The U-shape theorem requires the explicit small-time condition, and the paper does not test the multi-document question answering setup or relevance competition of the conjecture.
