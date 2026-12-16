---
type: result
summary: "In the ReLU soft committee machine with a teacher much narrower than the input dimension, an unrealizable student with half the teacher's units shows the same second-order specialization transition near alpha_c ~= 2 pi as a realizable one."
rigor: empirical
provenance: published
source: "[[afanah2026annealed]]"
locator: "Section III, Figure 2"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Noiseless labels]]", "[[Soft committee machine (definition)]]", "[[Rectified linear activation]]", "[[Squared loss]]", "[[Isotropic Gaussian covariates]]"]
unreported: [initialization, algorithm]
quantity: "[[Teacher-student generalisation error]]"
review: draft
---

Consider a [[soft committee machine (definition)|soft committee machine]] with the [[Rectified linear activation|ReLU activation]]: a student with $K_1$ hidden units, trained in the limit of large input dimension with $M \ll N$, on a noiseless data set of i.i.d. standard Gaussian inputs labelled by a teacher with $M$ hidden units and orthonormal weight vectors, by minimising the [[Squared loss]] between student and teacher outputs through the saddle points of its annealed free energy. When the student is unrealizable — $K_1 < M$, and the source shows $M/K_1 = 2$ — its generalisation error still falls to a permutation-symmetric plateau and breaks that symmetry at a critical load $\alpha_{\mathrm{c}} \approx 2\pi$ in a second-order phase transition, at the same location as for a realizable student, for a teacher much narrower than the input dimension ($\gamma = M/N \ll 1$), and the transition is largely independent of the ratio $M/K_1$ over the widths the source compares.

```quote
Figures 2 illustrate the learning behavior for $(N=10^{12},\gamma=10^{-6})$. As noted earlier, we compare different ratios $M/K$ for the unrealizable ($K<M$), realizable ($K=M$), over-realizable ($K>M$), and ultra-wide ($K\geq N$) cases. We observe a second-order phase transition at $\alpha_{c}\approx 2\pi$ for $\gamma\ll 1$, largely independent of $M/K$.
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here it counts units, not a kernel.
> - $\gamma$ — the ratio of teacher hidden units to input dimension, $\gamma = M/N$.
> - $\alpha_{\mathrm{c}}$ — the critical load: the number of training samples per adjustable weight at which the student's units stop being permutation symmetric.

## Method

The source minimises the annealed free energy of the soft committee machine, Eqs. (13) and (17) of the paper, numerically at $(N = 10^{12}, M = 10^6)$ and for the several ratios $M/K_1$ of Fig. 2, including the unrealizable $M/K_1 = 2$, and reads the learning curves of the generalisation error against the load (Section III, Figures 2 and 3). The same figure shows the realizable and over-realizable cases, and the symmetric plateau height decreases with increasing $K_1/M$ and saturates once $K_1 = N$.

## Remarks

- The transition is located in the limit $\gamma \ll 1$ of a teacher much narrower than the input dimension; the same paper reports that at finite $\gamma$ no phase transition occurs at all and the error decreases smoothly (Section III, Figure 3).
- The calculation is annealed: the annealed approximation is exact only in the high-temperature limit (Section II), and the source itself notes that its formalism becomes inaccurate deep in the specialised regime (Section III).
- The result says the transition happens at the same location for an unrealizable student; it does not say how the student's $K_1$ units divide the teacher's $M$ features among them: the paper's cross-regime conclusion (Section IV) states that in the specialised state each student unit learns a distinct teacher rule, a summary for $M \ll N$ rather than a measurement, and the calculation itself reduces the overlaps to three aggregated order parameters of Eq. (1) — the mean student-student overlap, the mean student-teacher overlap and the mean squared student-teacher overlap — so which teacher unit each student unit aligns with is not measured there. It does not follow from the source that the specialised state is reached by gradient descent: the source minimises a free energy, and names no training algorithm.
- The source writes the student width as `K`; this wiki reserves $K$ for a kernel, so this note writes $K_1$.