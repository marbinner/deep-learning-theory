---
type: paper
title: "Theoretical Limitations of Self-Attention in Neural Sequence Models"
authors: [Michael Hahn]
year: 2020
venue: "Transactions of the Association for Computational Linguistics"
arxiv: "1906.06755"
doi: "10.1162/tacl_a_00306"
summary: Proves that hard-attention transformers cannot model Parity or 2Dyck at any depth, and that soft-attention transformers converge to chance-level cross-entropy on Parity as the input grows; the results are asymptotic.
review: draft
---

## What it shows

- For every hard-attention transformer and every constant fraction of input positions, an input restriction exists that fixes all but that fraction of the inputs and leaves a function of the input that depends on a constant number of positions, independent of the input length (Theorem 1). Consequently hard-attention transformers cannot model Parity or 2Dyck (Corollary 2).
- For soft attention, exchanging one input symbol changes the decoder-layer activation by only $O(1/n)$ (Lemma 5), and a Lipschitz prediction head then cannot separate inputs that differ in one symbol at long lengths.
- On inputs drawn from a two-state automaton, the cross-entropy of a soft-attention transformer at predicting the next symbol converges to unigram chance level for Parity, and stays at least $\varepsilon$ above the optimal cross-entropy for 2Dyck, as the input length tends to infinity (Theorem 6).
- The limitations hold even with infinite precision and, in the hard-attention case, regardless of the activation functions and parameter magnitudes; they are about the asymptotic scaling of depth, heads and parameter norms with the input length.

> [!notation]
> - $\varepsilon$ — the constant gap from the optimal cross-entropy that the transformer stays above on 2Dyck.
> - $N$ — a bound on the input length, below which a transformer can be perfect.

## Limits

- The results are asymptotic: for every bound $N$ on the input length a transformer exists that is perfect on inputs of length at most $N$, provided its number of heads and layers, or its parameter norms, grow with $N$ (Section 7). The paper itself says the results therefore need not constitute conclusive evidence for practical limitations, pending non-asymptotic bounds.
- Parity and 2Dyck are chosen because they are sensitive to single symbols or to nesting; the paper does not claim the same limits for other formal languages.
- The soft-attention argument needs the prediction head to be Lipschitz in the final activations, which excludes unbounded heads.
