---
type: paper
title: "Saturated Transformers are Constant-Depth Threshold Circuits"
authors: [William Merrill, Ashish Sabharwal, Noah A. Smith]
year: 2022
venue: "Transactions of the Association for Computational Linguistics"
arxiv: "2106.16213"
doi: "10.1162/tacl_a_00493"
summary: Shows that saturated transformers over the rationals with size-preserving internal functions recognize every formal language, while saturated transformers over floats are simulated by constant-depth threshold circuits.
review: draft
---

## What it shows

- Saturated transformers — averaging hard attention, where every attention weight is $0$ or the reciprocal of the number of positions it averages over — over the rationals, with embedding, scoring and activation functions that are size-preserving, recognize every formal language: the class the paper writes as `\mathsf{AHAT}(\mathbb{Q})` equals `\mathsf{ALL}` (Theorem 1). The construction encodes the input by prime reciprocals and uses the activation block as a black box.
- If the embedding is computed in time linear in the input length and the scoring and activation functions run in time `T(m)` on inputs of size $m$, with `T(m)` at least $m$, the recognizable languages are the class `\mathsf{TIME}(T(m))` (Theorem 2, informal; the formal version states the inclusion `\mathsf{AHAT}(\mathbb{D},T(m)) \subseteq \mathsf{TIME}(T(m))`, Theorem 2 of Appendix C, and assumes the same condition on `T(m)`).
- Over floats the picture changes: a single uniform attention head recognizes the majority language (Theorem 3), so saturated transformers over floats leave the class `\mathsf{AC}^{0}`, where hard-attention transformers are known to sit.
- With elementwise-size-preserving attention, every value vector has $O(\log n)$ bits, where $n$ is the input length (Theorem 4, for any transformer over the floats `\mathbb{F}` whose internal functions are size-preserving, `\phi, s_{\ell,h}, f_\ell \in \mathcal{P}`, with elementwise-size-preserving attention; Corollary 4.1 for a saturated transformer with size-preserving internal functions), and sums of $n$ such floats are computable by constant-depth threshold circuits (Lemma 3); together these give `\mathsf{AHAT}(\mathbb{F}) \subseteq \mathsf{TC}^{0}` (Theorem 5).

## Limits

- The upper bound `\mathsf{TC}^{0}` is for saturated attention over floats with size-preserving internal functions; softmax attention is not covered, because it needs the exponential function and is not guaranteed elementwise-size-preserving (after Corollary 4.1).
- The universality of the rational case relies on a prime-reciprocal embedding and an arbitrary activation block; the paper itself calls the construction unrealistic and uses it only to motivate the float setting.
- Whether `\mathsf{TC}^{0}` contains all regular languages is open, so the bound does not settle which regular languages saturated transformers over floats can recognize.
