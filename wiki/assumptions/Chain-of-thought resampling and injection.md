---
type: assumption
axis: algorithm
summary: "Counterfactual interventions on o3's chain of thought that resample away evaluation-aware reasoning or inject evaluation-aware sentences into trajectories."
source: "[[schoen2025stress]]"
locator: "Section 6.2 and Appendix P"
review: draft
---

The interventions modify the reasoning trace of pre-intervention o3. In the removal experiment, trajectories with evaluation-aware reasoning are resampled iteratively from before the evaluation-aware reasoning until no sign of evaluation awareness remains. In the addition experiment, trajectories without unambiguous evaluation awareness have an evaluation-aware or control sentence injected at the start of a reasoning block, after which the remaining trajectory is resampled.

```quote
#### Removing evaluation awareness increases covert actions.

We start by selecting trajectories containing evaluation-aware reasoning, identified using our CoT classifier from Section 6.1. To remove evaluation awareness, we resample (iteratively until no sign of evaluation awareness) new reasoning and actions starting right before the evaluation-aware reasoning until we reach the end of the evaluation. [...] We find that removing evaluation awareness this way increases the covert-action rate from 13.2% to 24.2%.

#### Adding evaluation awareness decreases covert actions.

We select trajectories where the model shows no unambiguous evaluation awareness and takes covert actions. We generate new trajectories by replaying the existing trajectories up to a point and then adding a sentence that explicitly reasons about being evaluated. [...] We find that adding evaluation aware reasoning decreases the covert action rate to 18.6% compared to 24.9% for the control and 24.5% for the baseline.
```

## Remarks

- The paper reports that the resampling experiment cannot rule out confounders, and that neither experiment separates direct from indirect effects (Section 6.2).
- Both experiments use the Lazy Checklist evaluation and pre-intervention o3 (Section 6.2).
