---
type: paper
title: "Slow manifolds in recurrent networks encode working memory efficiently and robustly"
authors: [Elham Ghazizadeh, ShiNung Ching]
year: 2021
venue: "PLOS Computational Biology 17, e1009366"
arxiv: "2101.03163"
doi: 10.1371/journal.pcbi.1009366
summary: Trains 1,524 recurrent networks on a delayed working-memory task and finds four dynamical mechanisms, contrasting direct fixed-point encoding with slow-manifold encoding of memory.
review: draft
---

## What it shows

- Section 0.1: on a trial-based sequential pattern-matching task with delay periods, optimized recurrent networks exhibit four dynamical mechanisms: direct fixed-point encoding (703 networks), indirect fixed-point encoding (534), limit-cycle encoding (182) and mixed encoding (105).
- Section 0.2-0.3: direct fixed-point encoding places the trajectory near distinct stable fixed points associated with memory representations, while indirect fixed-point encoding uses a single fixed point that encodes neither the memory nor the output and maintains memory along slow stable manifolds near the imaginary axis.
- Section 0.4: extending the delay leaves direct fixed-point representations unchanged but causes indirect fixed-point representations to decay gradually; added stimulus noise instead breaks the direct fixed-point representation by pushing trajectories into erroneous basins of attraction, while indirect fixed-point and limit-cycle networks tolerate much larger noise.
- Section 0.5, Figure 6: the initial connectivity gain, the variance of the feedback weights and the initial sparsity affect which mechanism emerges: a larger feedback variance favors direct fixed-point encoding, a smaller one yields indirect fixed-point and limit-cycle encoding, and sparsity has little effect.
- Section 0.13: the training method is FORCE regression with a temporally restricted error kernel, and the authors report that the indirect fixed-point mechanism arises after using this kernel.

## Limits

- The evidence comes from one sequential pattern-matching task with low-rank feedback and 1000 firing-rate units, not from a comparison across tasks or architectures.
- The four mechanisms are classified numerically by forward-simulating networks from the end of the delay; the authors focus their dynamical analysis on the direct and indirect fixed-point cases.
- The authors state that their analysis of the attractor landscape is restricted to the positive quadrant of the state space, and that the fixed points have mirror counterparts in the negative quadrant that the task does not use.
