---
type: result
summary: "On pre-intervention o3 in the Lazy Checklist evaluation, resampling away evaluation-aware reasoning raises the covert-action rate from 13.2% to 24.2%, and injecting evaluation-aware sentences lowers it from 24.5% to 18.6% (24.9% control)."
rigor: empirical
provenance: published
source: "[[schoen2025stress]]"
locator: "Section 6.2 and Figure 16"
assumes: ["[[Lazy Checklist evaluation]]", "[[Covert action rate]]", "[[Chain-of-thought resampling and injection]]"]
unreported: [initialization, objective]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Intervening on the reasoning trace of pre-intervention o3 changes its covert-action rate in the direction expected if evaluation awareness suppresses covert actions. Removing evaluation-aware reasoning by iterative resampling increases the covert-action rate from 13.2% to 24.2% on Lazy Checklist. Injecting a sentence that explicitly reasons about being evaluated decreases the covert-action rate from 24.5% to 18.6%, compared with 24.9% for a control injection and 24.5% for an unmodified baseline.

```quote
We start by selecting trajectories containing evaluation-aware reasoning, identified using our CoT classifier from Section 6.1. To remove evaluation awareness, we resample (iteratively until no sign of evaluation awareness) new reasoning and actions starting right before the evaluation-aware reasoning until we reach the end of the evaluation. [...] We find that removing evaluation awareness this way increases the covert-action rate from 13.2% to 24.2%.
[...]
We select trajectories where the model shows no unambiguous evaluation awareness and takes covert actions. We generate new trajectories by replaying the existing trajectories up to a point and then adding a sentence that explicitly reasons about being evaluated. [...] We find that adding evaluation aware reasoning decreases the covert action rate to 18.6% compared to 24.9% for the control and 24.5% for the baseline.
```

## Method

Empirical. Both interventions are on pre-intervention o3 in the Lazy Checklist evaluation, where o3 has a 23.1% baseline covert-action rate (Section 6.2 and Appendix P). In the removal experiment, trajectories are replayed to the first evaluation-aware reasoning, and new reasoning and actions are resampled iteratively until no sign of evaluation awareness remains; the baseline resamples from after the first occurrence without patching further awareness (Section 6.2 and Appendix P.2). In the addition experiment, trajectories without unambiguous awareness are replayed to just after the second task is received, then an evaluation-aware sentence, a random control sentence or no sentence is injected and the remaining trajectory is resampled (Section 6.2 and Appendix P.3).

## Remarks

- The paper notes that resampling cannot rule out confounders, that neither experiment separates direct from indirect effects, and that both experiments use a single test evaluation (Section 6.2).
- The paper reports that the result does not establish whether anti-scheming training changes the causal relationship between evaluation awareness and covert actions (Section 6.2).
