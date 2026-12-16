---
type: paper
title: "Shannon Information and Kolmogorov Complexity"
authors: [Peter D. Grünwald, Paul Vitányi]
year: 2004
venue: "arXiv preprint"
arxiv: "cs/0410002"
summary: "A survey relating Shannon information and Kolmogorov complexity: it defines prefix Kolmogorov complexity, its invariance, the counting bound, the universal prior, uncomputability, and the relation of expected complexity to entropy."
review: draft
---

## What it shows

- Defines prefix Kolmogorov complexity relative to a reference universal prefix machine and states that the complexity is machine-independent up to an additive constant (Definition 2.6 and the paragraph after it, Section 2.2.1).
- Defines conditional prefix Kolmogorov complexity and identifies unconditional complexity with conditioning on the empty string (Definition 3.2).
- Shows by counting prefix codes that at most $2^k$ strings have complexity at most $k$, so among the strings of any fixed length the fraction with complexity at most $k$ is at most $2^k$ divided by the number of such strings (Section 2.2.2).
- Defines the universal distribution on finite binary strings as two to the minus Kolmogorov complexity, states that it dominates every lower semi-computable sub-probability mass function up to a multiplicative factor, and that its negative logarithm equals the complexity up to an additive constant (Section 2.2.4, Theorems 2.8 and 2.9).
- States that Kolmogorov complexity is not computable in general, although it is upper semi-computable (Section 2.2.4, Problem and Lacuna).
- Proves that for a computable probability mass function the expected Kolmogorov complexity exceeds the Shannon entropy by at most the complexity of the distribution plus a constant (Theorem 2.10, Section 2.3).

## Limits

- The arXiv record describes the paper as a survey draft with errors and refers the reader to the textbook of Li and Vitányi for the statements when in doubt; several theorems, including Theorems 2.8 and 2.9, are stated with a reference to that textbook rather than proved in the paper.
- The paper treats prefix Kolmogorov complexity; non-prefix variants are mentioned but not developed.
