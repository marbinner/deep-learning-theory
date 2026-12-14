---
type: paper
title: "A Formal Perspective on Byte-Pair Encoding"
authors: ["Vilém Zouhar", "Clara Meister", "Juan Luis Gastaldi", "Li Du", "Tim Vieira", "Mrinmaya Sachan", "Ryan Cotterell"]
year: 2023
venue: "Findings of the Association for Computational Linguistics: ACL 2023"
arxiv: "2306.16837"
doi: "10.18653/v1/2023.findings-acl.38"
summary: "Formalizes BPE training as a combinatorial optimization problem, proves that the greedy version approximates the best merge sequence within a constant factor given by the total backward curvature, and estimates that factor at 0.37."
review: draft
---

## What it shows

- Formalizes BPE as a combinatorial optimization problem: given a training string, find the length-$M$ merge sequence that maximizes the compression utility, the length of the string less the length of the string after the merges (Definition 2.5, Eq. 4).
- Proves that the greedy BPE algorithm — at each step the valid merge that locally maximizes the compression utility, in practice the most frequent pair — is a $\frac{1}{c(\mu^\star)}(1-\exp(-c(\mu^\star)))$-approximation of the best merge sequence of the same length $M$, where $c(\mu^\star)$ is the total backward curvature with respect to the optimum (Theorem 3.10).
- Estimates the total backward curvature by enumeration over short strings: $\hat c = 2.5$ over all strings on an alphabet of size 5, giving an approximation lower bound of $\approx 0.37$, and $\hat c_N = 2.0$ restricted to English text, giving $\approx 0.43$ (Section 3.3).
- Gives a faster implementation of BPE with runtime $O(N \log M)$ instead of $O(NM)$, and an exact program for the optimal merge sequence, which the paper notes runs in exponential time (Sections 4 and 5).

> [!notation]
> - $M$ — the number of merges the BPE training sequence contains.
> - $\mu^\star$ — the merge sequence of length $M$ that maximizes the compression utility of the training string.
> - $c(\mu^\star)$ — the total backward curvature of the compression utility with respect to $\mu^\star$; the source writes it `\sigma(\mu^\star)`, and this note writes it $c$ because $\sigma$ is the standard deviation in this wiki; the paper estimates it, it is not a theorem.
> - $N$ — the length of the training string.

## Limits

- The guarantee is about the compression utility of the training string, the number of characters the merge sequence removes from it; it says nothing about the downstream language-model loss or about how the tokenizer behaves on fresh strings.
- The total backward curvature has no formal bound: the constants $0.37$ and $0.43$ are estimates from enumeration over strings of length at most 15 and merge sequences of length at most 4, not theorems.
- The approximation ratio is for the greedy algorithm on one string; the paper does not claim the greedy merge sequence is the best tokenizer for language modeling.