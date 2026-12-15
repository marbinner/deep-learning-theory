---
type: paper
title: "Knowledge in Superposition: Unveiling the Failures of Lifelong Knowledge Editing for Large Language Models"
authors: [Chenhui Hu, Pengfei Cao, Yubo Chen, Kang Liu, Jun Zhao]
year: 2025
venue: "AAAI 2025 (Oral)"
arxiv: "2408.07413"
summary: Extends the closed-form linear-associative-memory update of ROME to a sequence of edits and derives an interference term governed by the normalized inner product of edit keys in the whitening space of the stored keys.
review: draft
---

## What it shows

- Extends the closed-form rank-one update of [[rank-one model editing]] from a single edit to a sequence of edits: after $n$ edits the projection matrix is the original matrix plus the sum of the $n$ rank-one updates, and the values that the updated matrix pairs with the stored keys pick up an interference term, one term per earlier edit ([[hu2025knowledge]], "Expanding to Lifelong Editing").
- Identifies the coefficient of each interference term, written `p` in the source: the normalized dot product of the two keys in the whitening space of their covariance, formed as the ratio of the whitened inner product to the whitened squared norm of the first key; lossless editing needs every off-diagonal coefficient to vanish, i.e. the keys of distinct pieces of knowledge to be orthogonal in the whitening space ([[hu2025knowledge]], "How to Understand $p(\cdot,\cdot)$", Eqns. (16)–(17) and Definition 1).
- Shows empirically that the interference is present in trained models: across GPT-2 Small/Medium/Large, GPT-J, Pythia-1B/2.8B/6.9B, Llama-2-7B/13B, Llama-3-8B and Llama-3.1-8B, the matrix of pairwise coefficients of the 128 sampled CounterFact items has non-zero off-diagonal entries in every layer of every model, with a zero-mean, heavy-tailed, high-kurtosis distribution ([[hu2025knowledge]], "Universal in Language Models", "Heavy-Tailed Distribution in Language Models").
- Reports a scaling law: kurtosis of the coefficient distribution rises with model size within a family, so larger models tend to store knowledge more orthogonally and interfere less; earlier layers interfere less than later ones, and the source reports that the Llama-2 architecture seems to superpose more than GPT-2 or Pythia at equal size ([[hu2025knowledge]], "Scaling Law for Superposition").
- Reports that continuous editing of GPT-J with ROME progressively reduces the confidence of untouched knowledge until the model forgets it, which the paper reads as the interference term accumulating ([[hu2025knowledge]], Appendix H).

## Limits

- The interference formula is derived from the closed-form update of [[meng2022locating]] and its descendants, so it holds for the layer as a linear associative memory; it says nothing about edits found by other means.
- The universality measurement is an observation of the coefficient matrix of 128 subjects per layer, not a theorem; the paper itself contrasts its rigorous derivation in the whitening space with the heuristic activation-space perspective of earlier superposition work.
- The paper does not give a bound on the number of edits a layer can retain, and its appendix experiment runs on a single model (GPT-J) with one editing method.