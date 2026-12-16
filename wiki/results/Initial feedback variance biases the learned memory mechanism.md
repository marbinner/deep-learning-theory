---
type: result
summary: In a sequential pattern-matching task, larger initial variance of feedback weights favors direct fixed-point memory, smaller values yield indirect fixed-point or limit-cycle memory, and initial sparsity has little effect.
rigor: empirical
provenance: published
source: "[[ghazizadeh2021slow]]"
locator: "Section 0.5 and Figure 6"
assumes: ["[[Recurrent network (definition)]]", "[[Sequential pattern matching task]]", "[[Temporally restricted FORCE training]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Across networks trained on the sequential pattern-matching task, [[ghazizadeh2021slow]] varies three properties of the initial connectivity: connectivity strength, the variance of the feedback weights and sparsity. Large feedback variance tends to produce direct fixed-point encoding, while smaller feedback variance leaves only indirect fixed-point and limit-cycle encoding; sparsity has no significant effect on trainability or on which mechanism emerges. The source also reports that for small connectivity gain the untrained network has one stable fixed point at the origin and the trained dynamics tend to become direct or indirect fixed-point encoding ([[ghazizadeh2021slow]], Section 0.5, Figure 6).

```quote
Finally, we sought to understand the factors prior to optimization that bias the emergent dynamics towards one type of mechanism versus another. We considered three main network properties: (i) the strength of connectivity, $g$, (ii) the variance of feedback, $\sigma_{f}$, and (iii) the sparsity of the initial connectivity matrix. We varied these parameters over their possible ranges.
[...]
Interestingly, the variance of feedback weights, $\sigma_{f}$ has a notable effect on the emergent dynamics; for large values of $\sigma_{f}$ the networks tend to form DFC models and as $\sigma_{f}$ decreases only IFC and LC models arise (Fig. 6b). The sparsity of initial connectivity matrix has no significant effect on the trainability of networks nor the emergent dynamics (Fig. 6c).
```

## Method

The source runs optimization for four initialization seeds across a grid of connectivity gain, feedback variance and sparsity values, counts the trainable networks and identifies the emergent mechanism of each by forward simulation after the delay ([[ghazizadeh2021slow]], Section 0.5, Figure 6 and Section 0.16). It reports the relative count of each mechanism across the grid.

## Remarks

- The finding is about this task, this network family and this training procedure; it does not identify the mechanism by which feedback variance changes the learned dynamics.
- The source reports that large random connectivity facilitates training, with poor trainability for small connectivity gain.
