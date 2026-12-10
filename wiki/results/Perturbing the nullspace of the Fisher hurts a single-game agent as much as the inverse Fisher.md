---
type: result
summary: Perturbing a single-game deep Q network's weights along the inverse Fisher hurts less than uniformly, but perturbing in the Fisher's nullspace hurts as much, which the authors read as under-estimated uncertainty.
rigor: empirical
provenance: published
source: "[[kirkpatrick2017overcoming]]"
locator: "Section 2.2, Figure 3C"
about: ["[[Catastrophic forgetting]]"]
unreported: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

[[kirkpatrick2017overcoming]] tested the quality of the Fisher information as an estimate of which parameters matter, by training a deep Q network agent on a single game and measuring how perturbing its parameters affected the agent's score. The agent was always more robust to perturbations shaped by the inverse of the diagonal of the Fisher information than to uniform perturbations, which the authors read as validating that the diagonal of the Fisher is a good estimate of how important a parameter is. Within their approximation, perturbing in the nullspace of the Fisher should have no effect on performance; empirically, however, perturbing in this space has the same effect as perturbing in the inverse Fisher space. The authors suggest that this means they are over-confident about certain parameters being unimportant, and that the chief limitation of the implementation is that it under-estimates parameter uncertainty.

```quote
First, the agent was always more robust to parameter perturbations shaped by the inverse of the diagonal of the Fisher Information (blue), as opposed to uniform perturbations (black). This validates that the diagonal of the Fisher is a good estimate of how important a certain parameter is. [...] Empirically, however, we observe that perturbing in this space (orange) has the same effect as perturbing in the inverse Fisher space. This suggests that we are over-confident about certain parameters being unimportant: it is therefore likely that the chief limitation of the current implementation is that it under-estimates parameter uncertainty.
```

## Method

The agent was trained on a single game (Breakout in Figure 3C of the source), and its score was measured as a function of the magnitude of a zero-mean Gaussian weight perturbation whose covariance is either uniform, the inverse of the Fisher information plus a ridge $(F+\lambda I)^{-1}$ with the wiki's ridge strength $\lambda$ and the identity matrix $I$, or uniform within the nullspace of the Fisher. The score was evaluated by running the agent for ten full game episodes, drawing a new random weight perturbation for every timestep (Figure 3C of the source). The same patterns were observed regardless of which game the agent was trained on.

## Remarks

- The result is empirical, and the source does not report the initialization, the loss or the sizes at which the experiment runs in the main text.
- This is a measurement of the quality of the Fisher information as an estimate of parameter importance, not a statement about the phenomenon itself; it bears on the explanation of the phenomenon because elastic weight consolidation weights its penalty by the diagonal of the Fisher.
- The source draws the conclusion that the implementation under-estimates parameter uncertainty from this measurement; that conclusion is the source's, and this note reports the measurement and the source's reading of it.

> [!notation]
> - $F$ — the diagonal of the Fisher information matrix of the agent: the estimate of which parameters matter for the game it was trained on.
