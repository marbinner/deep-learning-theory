---
type: concept
summary: "Recovering an overcomplete set of directions from their sparse combinations, the model behind sparse autoencoders."
home:
  - "[[Feature learning]]"
  - "[[Interpretability]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Under a bounded sparse signal model and bounds on the cumulative coherence and on the sparsity, the expected sparse coding objective has a local minimum within a controlled Frobenius radius of the reference dictionary; since the objective is invariant to sign flips and permutations of its atoms, this is identifiability only up to that equivalence class. For complete dictionaries and noiseless signals, local identifiability holds under an almost necessary condition on the Gram matrix of the dictionary.

**Sparse dictionary learning** is the problem of recovering an overcomplete set of directions — a *dictionary* — from training signals that are known or believed to be combinations of only a few of those directions. [[wu2016local]] note that expressing signals as sparse linear combinations of a dictionary has been successful in applications from image denoising to audio compression.

## Intuition

If every signal used all the atoms, the dictionary could not be identified at all: any invertible change of basis would produce the same signals. Sparsity is what pins the dictionary down. A signal that uses at most $k$ atoms lies in a union of low-dimensional subspaces, one for each support of $k$ atoms. The catch is quantified by [[Cumulative coherence]]: [[wu2016local]] state that for the reference dictionary to be locally identifiable, neither can its atoms be too linearly dependent nor the coefficient vectors too dense. When coherence is small enough — cumulative coherence at most $1/4$ in the cleanest theorem — the expected objective has a local minimum within a controlled Frobenius radius of the true dictionary (Theorem 1 of [[gribonval2015sparse]]); the source claims no algorithm finds it, and says that an algorithmic result would need a much larger neighbourhood, which its analysis does not give. For the hard-constraint formulation the problem is NP-hard ([[The sparse dictionary learning problem is NP-hard]]); the source of the positive result states no hardness for the $\ell_1$-penalized form, and the hardness paper says its result is not a consequence of the compressive-sensing hardness.

## The smallest model that shows it

The positive result is proved for a dictionary of unit-norm atoms whose cumulative coherence is at most $1/4$, under a bounded sparse signal model with coefficients bounded away from zero, in the limit of infinitely many signals: the expected objective then has a local minimum within an explicit Frobenius radius of the true dictionary. The hardness result is proved for the hard-sparsity formulation with one non-zero coefficient per signal and two atoms: the data can encode an instance of the densest cut problem, so an algorithm that solved the problem to $\varepsilon$-optimality would solve an NP-hard problem. Both settings are in the sections below.

## Formal statement

The objective is defined from the per-signal least-squares error over the best coefficients:

![[Sparse dictionary learning (objective)]]

The positive result bounds the coherence of the reference dictionary and holds under a bounded signal model:

![[A dictionary with cumulative coherence at most one quarter makes the true dictionary a local minimum of the sparse coding objective]]

The hardness result is worst-case and concerns the formulation with a hard sparsity constraint:

![[The sparse dictionary learning problem is NP-hard]]

The notion that the positive results establish is identifiability up to the unavoidable symmetries of the objective:

![[Local identifiability]]

The conditions they hold under are the sparse-signal model, its bounded variant and the bound on the coherence of the reference dictionary:

![[Sparse signals from a reference dictionary]]

![[Bounded sparse signal model]]

![[Incoherent reference dictionary]]

## Evidence and limits

- The positive result of [[gribonval2015sparse]] is proved for the population objective; the paper's finite-sample version of the same theorem needs an explicit sample size and tolerates outliers. For a dictionary that is not orthonormal, with noise, its resolution is limited from below by a quantity proportional to the relative noise level (equation (27) of the source); even for an orthonormal one the sample complexity then scales as the inverse square of the resolution.
- [[wu2016local]] prove a sufficient and almost necessary condition for local identifiability of a complete dictionary under noiseless Gaussian or Bernoulli-Gaussian coefficient models; their condition is stated on the Gram matrix of the dictionary and covers sparsities beyond the coherence bound, and translates to the finite sample. It applies to complete (square) dictionaries, not to overcomplete ones.
- The worst-case hardness of [[razaviyayn2015computational]] is worst-case over the data and for the hard-constraint formulation; the same paper proposes an iterative scheme whose iterates converge to the set of stationary points under certain mild assumptions, and reports image-denoising PSNR values comparable to K-SVD in simulation.
- What is not claimed anywhere: that any particular algorithm reaches the local minimum, that the minimum is unique beyond the trivial symmetries, or that the coherence bound is necessary.
- Overcompleteness is limited: the coefficient condition of the main theorem confines the number of atoms to roughly $p \lesssim m^2$, which the authors note is likely an artifact of the coherence-based proof.

## Relation to other ideas

[[gribonval2015sparse]] notes that a bound on [[Cumulative coherence]] implies the exact recovery condition (the irrepresentability condition in statistics), a sufficient support-recovery condition, and that the restricted isometry property is weaker than that coherence assumption. The notion the positive results establish is [[Local identifiability]]: the reference dictionary is a local minimum of the objective, and since the objective is invariant to sign flips and permutations of the atoms, it is determined only up to that equivalence class.