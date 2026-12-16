---
type: paper
title: "From Approximation Rates to Loss-Landscape Barrier Decay in Shallow ReLU Networks"
authors: [Saveliy Baturin]
year: 2026
arxiv: "2602.17596"
summary: Proves finite-width paths between points of a sublevel set of one-hidden-layer ReLU networks with bounded first-layer weights and an L1-penalized readout, with barrier O(m^{-1/(d-1)}) for d≥2 and exact connectivity for d=1.
review: draft
---

## What it shows

- Studies a one-hidden-layer ReLU network with first-layer rows in the Euclidean unit ball and an L1 penalty on the readout, and a data loss convex and globally Lipschitz in the scalar logit (Section 3, Assumption 3.1). Binary cross-entropy satisfies the loss condition; the quadratic loss does not.
- Proves a finite-width connectivity bound (Theorem 4.2): for any two points of a common sublevel set, a path joins them below an explicit maximum of the level, a reference-width approximation value, two loss-consistent compression values, and a first-order perturbation term. The proof replaces the quadratic perturbation step of [[freeman2016topology]] by a direct Lipschitz bridge (Lemma 4.1 and Remark 4.3).
- Shows that the regularized approximation values satisfy $e(q)-e_{\infty}=O(q^{-1/2})$ (Lemma 5.6). Sphere covering and cluster merging give $O\left(\left(\frac{q+1}{m}\right)^{1/(d-1)}\right)$ compression for $d \ge 2$ (Lemma 5.2), while for $d = 1$ a two-ray compression gives $e(2)=e_{\infty}$ (Lemma 5.4).
- Proves that for every fixed level $\tau > e_{\infty}$, the sublevel thickening satisfies $\mathfrak{b}_m(\tau)=O(m^{-1/(d-1)})$ for $d\ge2$ and every sufficiently large $m$, and $\mathfrak{b}_m(\tau)=0$ for $d=1$ and every $m\ge4$ (Theorem 5.5). For moving levels $\tau_m\ge e(m)$ bounded, the thickening tends to zero for $d\ge2$, vanishes for $d=1$ and $m\ge4$, and decays as $O(m^{-1/(d+1)})$ under the standing assumptions (Corollaries 5.7 to 5.9).
- Reports a computational diagnostic on finite seeded distributions at input dimensions $1, 2, 4$ and widths $8$ to $128$, with a Huber loss, a binary-cross-entropy rerun and a dense-representation stress test (Section 6). The experiment checks the construction's certificates on finite endpoint pairs and does not estimate the supremum in the definition of the thickening (Section 6.1).

## Limits

The theorem concerns the expected risk on a data distribution, not the empirical risk on a finite sample, and assumes one hidden layer, first-layer weights in the unit ball, an L1 penalty on the readout, inputs of finite second moment, and, for almost every label, a convex loss globally Lipschitz in the logit with finite expected absolute value at zero, together with a uniform lower bound on the expected risk. It does not assert exact finite-width connectivity for $d\ge2$; the barrier tends to zero as the width grows (Section 1 and Theorem 5.5). The paper makes no statement about deep networks or about paths found by gradient descent or other training algorithms, and the one-dimensional exact result is only for widths $m\ge4$ (Section 1 and Section 7).

> [!notation]
> - $\tau$ — the loss level.
> - $q$ — a reference width smaller than the network width.
> - $e(q)$ — the minimum objective at reference width $q$.
> - $e_\infty$ — the limit of $e(q)$ as the width grows.
> - $\mathfrak{b}_m(\tau)$ — the sublevel thickening at level $\tau$.
