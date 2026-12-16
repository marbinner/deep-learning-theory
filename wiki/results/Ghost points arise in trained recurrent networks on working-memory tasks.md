---
type: result
summary: Rank-two and full-rank recurrent networks trained on delayed cue-discrimination and delayed match-to-sample tasks can maintain working memory through transient ghost-induced bottlenecks rather than stable attractors.
rigor: empirical
provenance: published
source: "[[dinc2026ghost]]"
locator: "Sections III.3 and IV.1"
assumes: ["[[Recurrent network (definition)]]", "[[Delayed cue-discrimination task]]"]
architectures: ["[[Recurrent networks]]"]
uses: ["[[Ghost point]]", "[[Slow point]]"]
review: draft
---

In rank-two recurrent networks trained on delayed cue-discrimination and delayed match-to-sample tasks, [[dinc2026ghost]] reports that working-memory behavior arises through transient bottlenecks near [[Ghost point|ghost points]] in a two-dimensional latent space, not through trapping trajectories in stable attractors. In the delayed cue-discrimination task, early bistable fixed points are followed by cue-specific ghosts that prolong trajectories near the decision boundary and suppress premature responses; in the delayed match-to-sample task, ghosts on and near oscillatory cycles gate passage through the delay. The source reports analogous ghost points and slow points in representative full-rank networks trained on the same tasks ([[dinc2026ghost]], Sections III.3, IV.1 and Figures 4-5).

```quote
Taken together, our results on the DCD and DMTS tasks suggest that rank-two RNNs can acquire working-memory behavior through transient, ghost-induced bottlenecks in a two-dimensional latent space. These bottlenecks emerged alongside loss jumps and enabled short-lived memory via slow passage near ghosts, providing an effective delay without trapping the dynamics in stable attractors. Thus, although our study of the delayed-activation task may appear to be a highly constrained scenario, ghosts arise naturally across distinct working-memory tasks.
```

## Method

The source trains rank-2 networks with stochastic gradient descent or Adam on delayed cue-discrimination and delayed match-to-sample tasks, visualizes their two-dimensional latent phase portraits, and identifies slow points, ghosts and fixed points from speed minima and Jacobian spectra ([[dinc2026ghost]], Sections III.3 and IV.1, Figures 4 and 5). For full-rank networks it extracts speed minima by numerically minimizing the squared speed along recorded trajectories.

## Remarks

- The finding is reported for the particular task timings, initializations and learning rates of the source's experiments.
- In the delayed cue-discrimination task the network first acquires bistable fixed points for the Go and NoGo responses and only later acquires ghosts to delay the output; the memory mechanism is therefore a combination of fixed points and ghost-induced slow regions, not ghosts alone.
