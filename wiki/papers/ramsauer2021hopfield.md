---
type: paper
title: "Hopfield Networks is All You Need"
authors: [Hubert Ramsauer, Bernhard Schäfl, Johannes Lehner, Philipp Seidl, Michael Widrich, Thomas Adler, Lukas Gruber, Markus Holzleitner, Milena Pavlović, Geir Kjetil Sandve, Victor Greiff, David Kreil, Michael Kopp, Günter Klambauer, Johannes Brandstetter, Sepp Hochreiter]
year: 2020
venue: "arXiv preprint"
arxiv: "2008.02217"
summary: Gives a continuous-state modern Hopfield network with a log-sum-exp energy, global convergence, exponentially many stored patterns, one-step retrieval, and an update that is transformer attention.
review: draft
---

## What it shows

- Defines a modern Hopfield network with continuous states: $P$ stored patterns $\omega_\mu \in \mathbb{R}^d$, an energy $E$ that is a log-sum-exp of the overlaps of the state with the patterns plus a quadratic term, and an update of the state that is a softmax-weighted average of the patterns, with inverse temperature $\beta$ and largest pattern norm $M$.
- Proves that the update converges globally to a stationary point of the energy (Theorems 1 and 2), which strengthens the binary modern Hopfield network of Demircigil et al. (2017) to continuous states while keeping its exponential capacity and fast retrieval.
- Proves that the number of random patterns on a sphere that can be stored is at least $\sqrt{\delta}\, c^{(d-1)/4}$ with probability $1-\delta$, where $c > 1$ for a range of $\beta$, pattern radius and dimension (Theorem 3); for example $c \ge 1.3718$ with $\beta=1$, radius $\sqrt{d-1}$, $d = 75$ and $\delta = 0.001$.
- Proves that one update retrieves a pattern to within a distance that is exponentially small in the pattern's separation $\Delta_\mu$ (Theorems 4 and 5), so patterns that are well separated are retrieved in a single step.
- Shows algebraically that the update rule multiplied by a value matrix is the softmax of the scaled query-key scores times the value matrix, which is the attention of a transformer, when the patterns are read as keys and the states as queries (Section 2, Eq. (10), and Appendix A.4).
- Builds Hopfield layers for pooling, memory and prototype learning, and uses them on multiple-instance learning, immune-repertoire classification, UCI benchmarks and drug design; it also classifies the heads of a pretrained BERT model by the kind of energy minimum they implement.

> [!notation]
> - $E$ — the energy of the modern Hopfield network: a log-sum-exp of the overlaps plus a quadratic term.
> - $\omega_\mu$ — a stored pattern: a vector in $\mathbb{R}^d$.
> - $\mu$ — an index over the stored patterns.
> - $P$ — the number of stored patterns.
> - $\beta$ — the inverse temperature of the softmax.
> - $M$ — the largest norm of the stored patterns.
> - $\delta$ — the tolerated failure probability of the capacity bound, written `p` in the source.
> - $c$ — the base of the capacity bound.
> - $\Delta_\mu$ — the separation of a stored pattern from the others.

## Limits

The capacity theorem is about random patterns on a sphere with a fixed norm, and its constants are existence statements for particular settings of the temperature, the radius and the dimension; the retrieval theorem holds for any patterns, with a bound that is strong when the separation is large. The identification with attention is an algebraic identity for one layer, not an account of what trained transformers compute. The experiments are on the paper's own layers and benchmarks, and the energy is specific to the softmax interaction, so the results do not transfer to every associative memory or to every attention variant.
