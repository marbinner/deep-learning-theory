---
type: paper
title: "Rademacher complexity and spin glasses: A link between the replica and statistical theories of learning"
authors: [Alia Abbara, Benjamin Aubin, Florent Krzakala, Lenka Zdeborová]
year: 2020
venue: "Proceedings of the First Mathematical and Scientific Machine Learning Conference, PMLR 107:27-54"
arxiv: "1912.02729"
doi:
summary: "Shows that for a single threshold unit on Gaussian inputs the replica ground state energy determines the Rademacher complexity exactly, so replica results become rigorous high-dimensional bounds and vice versa."
review: draft
---

## What it shows

Let $\mathfrak{R}_m(\mathcal{F})$ be the Rademacher complexity of a hypothesis class $\mathcal{F}$ on $m$ samples and $e_{\mathrm{gs}}$ the ground state energy per dimension of the associated spin-glass model at zero temperature; the number of samples per input dimension is $\alpha = m/d$.

- In the high-dimensional limit, for the perceptron and committee-machine models on Gaussian inputs, the Rademacher complexity is given by the ground state energy computed by replica methods: $\mathfrak{R}_m(\mathcal{F}) = 1$ below the Gardner capacity $\alpha_c$ (the largest samples per dimension that can be fit) and $\Theta(\sqrt{\alpha_c/\alpha})$ above it (Sections 4-5).
- Many classical replica results (Gardner capacities, ground state energies, phase diagrams of committee machines) can be reinterpreted as rigorous Rademacher-complexity bounds in the high-dimensional limit (Sections 1, 5-6).
- Conversely, bounds of statistical learning theory constrain the ground state energies of some full-replica-symmetry-breaking models (abstract, Section 5.3).

> [!notation]
> - $\mathfrak{R}_m(\mathcal{F})$ — the Rademacher complexity of the hypothesis class $\mathcal{F}$ on $m$ samples; the source writes it as `\mathfrak{R}_{m}`.
> - $e_{\mathrm{gs}}$ — the ground state energy per input dimension of the spin-glass model at zero temperature; the source writes it as `e_{\rm gs}`.
> - $\alpha$ — the number of samples per input dimension, $m/d$; the source writes it as `\alpha`. The subscript $c$ on it names the Gardner capacity, the largest samples per dimension that can be fit.
> - $c$ — the subscript that names the Gardner capacity on $\alpha$: $\alpha_c$ is the largest number of samples per input dimension that can be fit.

## Limits

- The identification of the Rademacher complexity with the replica ground state energy is made where the replica computation is exact (integer or tractable cases); the general equivalence of the two approaches is argued through examples, not proved for every model (Section 6).
- The models treated are synthetic teacher-student setups with Gaussian inputs; nothing is said about real architectures or about the dynamics of training algorithms (Sections 1, 6).