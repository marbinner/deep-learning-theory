---
type: result
summary: "Trained from symmetric weights on 128 sampled relabellings per step, a two-head search layer moves far from the symmetric set early on and later comes back close to it; much larger batches keep it near the set in the early phase."
rigor: empirical
provenance: published
source: "[[ma2026transformers]]"
locator: "Section 5, Figure 1; Appendix C.2, Figure 3"
assumes: ["[[Depth-first search on a directed graph as a token sequence]]", "[[Relabellings of one depth-first search on a star graph]]", "[[Two-head linear attention search layer on a fixed copy layer]]", "[[Small symmetric start that tells equal vertices from different ones]]", "[[Cross-entropy of the next token]]", "[[Online batches from the data distribution]]"]
uses: ["[[Relabelling-symmetric weights of the search layer]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Specialization of attention heads]]"]
review: draft
---

Train a [[Two-head linear attention search layer on a fixed copy layer|two-head search layer]] for $N=16$ vertices by gradient descent with learning rate $0.05$ from [[Small symmetric start that tells equal vertices from different ones|a small symmetric start]]. Each step uses 128 random [[Relabellings of one depth-first search on a star graph|relabellings of one depth-first search]] and not all of them. Measure the distance of a trained matrix from the set of [[Relabelling-symmetric weights of the search layer|symmetric weights]], divided by the norm of the matrix, and count time as learning rate times steps.

- Early in training the distance reaches $0.7$ to $0.9$ for the two matrices of the backtracking head. Around time 15 the mean diagonal and off-diagonal values differ by up to $0.9$ from those of exact training.
- It then falls below $10^{-2}$ from about time 70 on, and is at most $6\times10^{-4}$ at the end, at time $5\times10^5$.
- The early phase was run again with larger batches. With 8192 relabellings or more the distance stays below $0.03$. With 512 or 2048 the excursion is only partly smaller.

```quote
the relative distance of ${\bm{B}}_{1}$ and ${\bm{B}}_{2}$ reaches $0.7$–$0.9$ and the effective scalars differ from the reduced flow by up to $0.9$ at $t\approx 15$. The iterate then returns: the distance is below $10^{-2}$ from $t\approx 70$ on and at most $6\times 10^{-4}$ at $t=5\times 10^{5}$
```

> [!notation]
> - $N$ — the number of vertices of the graph.

## Method

Empirical, Section 5 and Appendix C.2. The centre of the training graph has 8 children. The two starting values are $1/N^2$ and half of it. The run has $10^7$ steps in double precision, and the distance is the Frobenius norm of the difference between a matrix and its symmetric part, relative to the norm of the matrix. The source reports that a learning rate ten times smaller at the same batch size has no effect on the excursion. It does not say how many runs were made with this start.

## Remarks

- **What it shows about attraction.** Noise from sampling pushes the weights out of the set, and something in the training brings them back. The source calls the excursion a sampling effect. It has no proof that the set attracts.
- **All starts lie inside the set.** The source also makes three runs from weights whose entries are all equal, which is again a symmetric start. It does not report a run from random weights far from the set.
- **The distance is relative to the norm of the matrix.** The norm grows during training, but only like the logarithm of time. That is too slow to explain a fall by a factor of more than 1000, so the part outside the set must itself shrink. This is a conclusion of this note from the numbers above. The source does not show that part separately.
