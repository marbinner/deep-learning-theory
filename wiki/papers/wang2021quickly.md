---
type: paper
title: "Quickly Finding a Benign Region via Heavy Ball Momentum in Non-Convex Optimization"
authors: [Jun-Kun Wang, Jacob Abernethy]
year: 2021
venue: "arXiv preprint, arXiv:2010.01449"
arxiv: "2010.01449"
summary: Proves that heavy-ball momentum enters a benign region of two non-convex problems — phase retrieval and cubic-regularized minimization — faster than plain gradient descent.
review: draft
---

## What it shows

- Identifies two non-convex problems on which heavy-ball momentum has a provable advantage over plain gradient descent: phase retrieval, recovering the signal up to sign from quadratic measurements, and the cubic-regularized problem that is a sub-routine of the Nesterov–Polyak cubic-regularized method.
- Theorem 1: from a Gaussian-type initialization, heavy ball enters a strongly convex neighborhood of the solution in about $\log d$ divided by the step size times a factor that grows with the momentum parameter; after entering, the distance to the solution shrinks linearly. The larger the momentum parameter, the sooner heavy ball enters.
- Theorem 2: the same picture for the cubic-regularized problem: the larger momentum parameter, the faster the iterate reaches the region where the objective is one-point strongly convex around its unique minimizer.
- The mechanism is one simple scalar recursion: a component that grows under plain gradient descent grows faster under heavy ball, and the extra growth is proportional to the momentum parameter. The authors present it as the key tool for heavy ball in non-convex optimization, and note it also arises in top-eigenvector computation and saddle escape.
- The paper carries an erratum: the proof of Theorem 1 has a bug that the authors were working on at the time of the latest version.

## Limits

- The results are for two deterministic non-convex problems, not for stochastic gradient descent with momentum on deep networks; the paper's own framing is that understanding the simplest setting comes first.
- The second stage of phase retrieval (linear convergence inside the benign region) relies on existing local results rather than new analysis, and for the cubic-regularized problem the authors are not aware of a result that heavy ball stays in the benign region once it enters; they observe it empirically.
- The arXiv page of the latest version carries an erratum about a bug in the proof of Theorem 1.