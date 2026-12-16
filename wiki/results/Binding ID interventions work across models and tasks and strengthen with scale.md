---
type: result
summary: "Across the Pythia and LLaMA families and several binding tasks, entity and attribute mean interventions produce the expected cyclic shift on most tasks, and their effect increases with model scale."
rigor: empirical
provenance: published
source: "[[feng2024binding]]"
locator: "Section 5, Generality of binding ID vectors, Figure 6"
about: ["[[Entity binding]]"]
assumes: ["[[Binding task]]", "[[Autoregressive next-token objective]]", "[[A range of model scales]]"]
unreported: [initialization, algorithm]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Across the models of the Pythia and LLaMA families that [[feng2024binding]] test on the capitals task, and across several binding tasks tested on LLaMA-30b, mean interventions on entities or attributes induce the expected cyclic shift of binding pairs on most tasks, as measured by median-calibrated accuracy on a three-pair context. The paper reports that the intervention's effectiveness increases with model scale and reads this as larger models having more robust structured representations. The task set includes capitals, parallel, shapes, fruits and bios, and LLaMA-65b is absent from the model comparison for computational reasons.

```quote
Generality of binding ID vectors. We evaluate the generality of binding vectors across models and tasks. For a (model, task) pair, we compute the median-calibrated accuracy on the $n=3$ context under three conditions: (1) the control condition in which no interventions are performed, and the (2) entity and (3) attribute conditions in which entity or attribute mean interventions (section 4.1) are performed. We use the mean interventions to permute binding pairs by a cyclic shift and measure accuracy according to this shift (see appendix F). As shown in Figure 6, the interventions induce the expected behavior on most tasks; moreover, their effectiveness increases with model scale, suggesting that larger models have more robust structured representations.
```

## Method

For each model and task the source computes the mean median-calibrated accuracy on a three-pair context in three conditions: no intervention, an entity mean intervention and an attribute mean intervention, using cyclic shifts over the three pairs and averaging over the two shift directions (Appendix F). The left panel of Figure 6 varies the model over Pythia and LLaMA on capitals, and the right panel varies the task on LLaMA-30b.

## Remarks

The source reports that the effect is not present in every sufficiently small model, and that the bios task, whose attributes are several tokens long, behaves differently from the one-token tasks. The result is an observation across the scales and tasks the source tested, not a theorem about every language model.
