---
type: paper
title: "Efficient Learning and Symmetry Discovery under Exact Invariances"
authors: ["Ashkan Soleymani", "Behrooz Tahmasebi", "Patrick Jaillet", "Stefanie Jegelka"]
year: 2026
venue: "Conference on Learning Theory (COLT) 2026"
arxiv: "2609.07031"
summary: "Polynomial-time algorithms for exact invariant regression under known finite or infinite groups, and for discovering an unknown bounded-index subgroup of a finite group with minimax-optimal risk."
review: draft
---

## What it shows

- Theorem 4.2 and Proposition 4.1: for a known compact group $G$ acting smoothly and isometrically on a $d$-dimensional compact manifold (or a finite-dimensional invariant Hilbert space), randomized subset selection finds $O(r^2 \log(1/\delta))$ group elements whose fixed-point intersection equals the invariant subspace, with probability at least $1-\delta$. Spectral averaging with this subset runs in time polynomial in $n$, $d$ and $\log(1/\delta)$ independent of $|G|$ and returns an exactly $G$-invariant estimator with excess risk $O(n^{-s/(s+d/2)})$ in Sobolev regression or $O(\dim(\mathcal{H}^G)/n)$ in finite-dimensional settings, the latter minimax optimal over invariant functions. This extends polynomial-time exact invariant learning from finite known groups to infinite groups.
- Theorem 4.4 and Algorithm 3: for an unknown subgroup $G_0$ of a known finite reference group $G$, with $|G_0| \ge \kappa |G|$, inputs on a $d$-dimensional manifold, and an $G_0$-invariant target drawn isotropically from the $G_0$-invariant subspace, a randomized sampling and held-out hypothesis-test procedure returns a generating set of size $O(\log|G_0|)$ for $G_0$ and an exactly $G_0$-invariant estimator in time polynomial in $n$, $d$, $1/\kappa$, $\log|G|$ and $\log(1/\delta)$ with probability at least $1-\delta$. The estimator attains excess risk $O(n^{-s/(s+d/2)})$ in Sobolev regression or $O(\dim(\mathcal{H}^G)/n)$ in finite-dimensional settings, which the paper states is minimax optimal over $G_0$-invariant functions in $\mathcal{H}$ in the finite-dimensional case.
- The discovery algorithm tests each sampled candidate group element by comparing an unconstrained spectral-averaging estimator with one constrained to be $g$-invariant on a held-out set, and retains elements whose constraint reduces test error; random Cayley graph and expander results ensure that $O(\log|G_0|)$ sampled elements from $G_0$ generate it with high probability (Section 4.3).
- Section 4.2 states that the Sobolev guarantee matches the no-invariance Sobolev rate rather than the sharper invariant minimax rate, and leaves the optimal computational–statistical trade-off in Sobolev spaces open; Section 5 leaves open whether a deterministic polynomial-time algorithm exists for exact invariance under infinite groups.

## Limits

- The symmetry-discovery guarantee is stated for finite reference groups and bounded-index subgroups ($|G_0| \ge \kappa|G|$); the paper says the approach relies on finite-group tools and does not directly extend to infinite groups (Section 4.3, "Scope of the results").
- Discovery assumes the target is drawn isotropically from the $G_0$-invariant subspace to make the symmetry statistically identifiable; without a separation condition, several distinct subgroups can be compatible with the data (Section 4.3).
- The learner is spectral averaging in a Hilbert feature space (finite-dimensional or Sobolev family truncated to $O(\sqrt{n})$ eigenfunctions), not a neural network trained by gradient descent; the paper gives statistical and computational guarantees for this estimator, with oracle access to Haar-uniform group samples in the infinite-group case.
- In Sobolev regression the rate is not claimed to be the sharp invariant minimax rate; the paper states that determining the optimal computational–statistical trade-off remains open.

> [!notation]
> - $G$ — the known finite reference group.
> - $G_0$ — the unknown subgroup whose invariance the target has; the source writes it `H`.
> - $\kappa$ — the lower bound on $|G_0|/|G|$.
> - $r$ — the dimension of the invariant Hilbert feature space.
> - $\delta$ — the failure probability of the randomized procedure.
> - $s$ — the Sobolev smoothness order.
> - $g$ — a sampled group element.
