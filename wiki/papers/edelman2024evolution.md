---
type: paper
title: "The Evolution of Statistical Induction Heads: In-Context Learning Markov Chains"
authors: ["Benjamin L. Edelman", "Ezra Edelman", "Surbhi Goel", "Eran Malach", "Nikolaos Tsilivis"]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2402.11004"
summary: "Introduces in-context learning of Markov chains, where each sequence comes from its own random transition matrix, and reports a three-stage learning process in small transformers."
review: draft
---

## What it shows

- Defines the in-context learning of Markov chains (ICL-MC) task: a transition matrix is drawn from a prior, a sequence is drawn from the resulting chain, and the model predicts the next token from the prefix (Section 2.1).
- Constructs a single-head two-layer attention-only transformer whose output gives the empirical bigram statistics of the prefix (Proposition 2.2).
- Reports that two-layer attention-only transformers trained on ICL-MC pass through three stages, uniform, unigram and bigram, with a rapid loss drop at the transition to the bigram solution, and that a one-layer transformer fails to make the transition (Section 3.1, Figures 1 and 3).
- Reports that removing the in-context unigram signal from the training distribution removes the long plateau and speeds up learning of the bigram solution, even when the models are evaluated on the original distribution (Section 3.1, Figure 4(a)).
- Analyses a minimal two-layer model, with a lemma on the first two gradient steps (Lemma 3.1) and a result that two gradient steps with curriculum learning reach the bigram solution (Proposition 3.2, and Proposition A.3 in the appendix).
- Extends the task to $n$-grams and reports the same hierarchical learning for 3-grams (Section 3.3, Figure 5).

## Limits

- The construction of Proposition 2.2 is an existence result for weights; the paper's account of what training finds is empirical.
- The optimization analysis is for the simplified minimal model of Eq. (8), not for the transformer.
- The experiments use two- or three-state chains in most settings, sequence lengths 100 or 200, and small attention-only transformers; the paper does not claim that its findings extend to natural language.