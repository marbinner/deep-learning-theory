---
type: paper
title: "On the Limits of Language Generation: Trade-Offs Between Hallucination and Mode Collapse"
authors: [Alkis Kalavasis, Anay Mehrotra, Grigoris Velegkas]
year: 2025
venue: "Proceedings of the 57th Annual ACM Symposium on Theory of Computing (STOC 2025)"
arxiv: "2411.09642"
summary: Proves that for non-identifiable language collections no generator with decidable membership oracle problem achieves breadth, while consistency without breadth is possible at an exponential rate.
review: draft
---

## What it shows

- Consistent language generation without breadth is possible for every countable collection of languages in a statistical setting where samples are drawn i.i.d. from an unknown distribution supported on the target language. The generation error can decay at rate $\mathrm{e}^{-n}$, and no algorithm can achieve a faster rate for collections non-trivial for generation (Theorem 3.2).
- For every countable collection that is non-trivial for generation and not identifiable in the limit, no generating algorithm whose membership oracle problem is decidable can achieve breadth, at any rate (Theorem 3.3). Identifiable collections that are non-trivial for generation do admit generators whose membership oracle problem is decidable, with breadth at almost exponential rates.
- The membership oracle problem is decidable for every token-by-token generator, a class that includes next-token language models (Theorem 3.4).
- In the online adversarial setting, no generator with decidable membership oracle problem generates with breadth from a non-identifiable collection (Theorem 3.5).
- The impossibility extends to two relaxations, unambiguous generation and approximate breadth, for stable generators with decidable membership oracle problem (Theorems 3.6, 3.8 and their online analogues Theorem 3.7, Theorem 3.9).
- When negative examples are provided alongside positive ones, every countable collection is identifiable, and hence can be generated with consistency and breadth, at rate $\mathrm{e}^{-n}$ (Theorem 3.13 and Proposition 6.5).

## Limits

Breadth is defined by convergence of the generator's support to the unseen part of the target language as the sample size grows; the impossibility results assume that the membership oracle problem of the generator is decidable, and the relaxed-breadth results add a stability assumption. The paper studies existence and rates in a statistical model, not the training of a particular finite network or empirical language model. The consistency result allows the generator to omit most of the target language, which is the mode collapse the paper names.
