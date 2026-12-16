---
type: result
summary: Separate JEPA encoders on injective renderings of one finite world with shared positive pairs, population optima and minimizers unique up to rotation learn the same embedding up to one rotation each.
rigor: proved
kind: theorem
provenance: published
source: "[[balestriero2026proving]]"
locator: "Section 2.1, The Platonic Representation Theorem; Section 1, Contribution 1"
assumes: ["[[Joint-embedding predictive architecture (definition)]]", "[[Injective renderings of one finite world with shared positive pairs]]", "[[Rotation-invariant JEPA objective with second-order anti-collapse]]", "[[Minimizer of the JEPA objective unique up to rotation]]", "[[Infinite amounts of training data]]", "[[Exact minimizer of the training objective]]"]
independent-of: [target, initialization]
shows: ["[[Representational similarity]]"]
supports: ["[[The platonic representation hypothesis (conjecture)]]"]
review: draft
---

Let a finite world be observed by $M \ge 2$ modalities through injective renderings, with positive pairs shared across modalities and drawn from one distribution on world states, and let each modality train a [[Joint-embedding predictive architecture (definition)|joint-embedding predictive architecture]] with a [[Rotation-invariant JEPA objective with second-order anti-collapse|rotation-invariant objective with second-order anti-collapse]], at a population optimum whose [[Minimizer of the JEPA objective unique up to rotation|minimizer is unique up to rotation]]. Then the encoders of every two modalities learn the same embedding up to one rotation each: for encoders $\psi_a$ and $\psi_{a'}$ of modalities $a$ and $a'$, there are orthogonal transformations $Q_a$ and $Q_{a'}$ of the embedding space such that

$$\psi_a(g_a(z)) = Q_a Q_{a'}^\top \psi_{a'}(g_{a'}(z))$$

for every world state $z$. Equivalently, every encoder is an orthogonal transform of one common embedding of the world.

```quote
In words, encoders that never see each other’s modality, and whose renderings need not be related beyond describing the same world, learn the same embedding up to one rotation each: in this idealized JEPA setting–one finite world rendered injectively, shared positives, population optima, and minimizers unique up to rotation–the PRH becomes a theorem, for images and texts as for any other set of modalities.
```

> [!notation]
> - $Q_a$ — an orthogonal transformation of the embedding space for a modality; $Q_a^\top$ is its transpose.

## Proof

The source proves the statement in Appendix A.2 (and states it in Section 2.1). Because each rendering $g_a$ is injective, the objective on observations of modality $a$ is the objective on world states composed with $g_a^{-1}$; under the shared positive pairs all modalities therefore minimize the same functional of a map on the world. The minimizers of that functional lie in one rotation orbit, so each encoder agrees with one common embedding of the world up to an orthogonal transformation. For a whitened JEPA the source identifies the minimizer with the top-$\kappa$ eigenvectors of the normalized adjacency matrix of the positive-pair graph by Ky Fan's maximum principle, unique up to an orthogonal transformation when the spectrum has a gap, and applies a Davis–Kahan bound when the two modalities' positive pairs differ.

## Remarks

- This proves a special case of the [[The platonic representation hypothesis (conjecture)]], under further conditions rather than in general: the hypothesis allows architectures, objectives and data that need not be JEPAs with shared positive views, population optima, an identity predictor, or a spectral gap. The result is therefore evidence for the conjecture (`supports`) and not an implication (`implies`).
- The source notes that minimizers under LeJEPA's full-distribution constraint are left as an assumption, and that JEPAs with a learned predictor or world model are outside the theorem ([[balestriero2026proving]], Section 2.1).
- When positive pairs differ between modalities, the source bounds the misalignment after the best rotation by the mismatch of their positive-pair kernels and the spectral gap ([[balestriero2026proving]], Section 2.2).
