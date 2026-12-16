---
type: assumption
summary: The language models compared span a range of parameter scales rather than a single fixed size.
axis: regime
source: "[[feng2024binding]]"
locator: "Section 5, Generality of binding ID vectors, Figure 6"
review: draft
---

The observations are made on language models of several sizes from the families studied, so that model scale varies across the models compared rather than being held at one size. The models are compared at fixed task and intervention, and the finding is how the intervention's effect changes with model scale.

```quote
Generality of binding ID vectors. We evaluate the generality of binding vectors across models and tasks. For a (model, task) pair, we compute the median-calibrated accuracy on the $n=3$ context under three conditions: (1) the control condition in which no interventions are performed, and the (2) entity and (3) attribute conditions in which entity or attribute mean interventions (section 4.1) are performed. We use the mean interventions to permute binding pairs by a cyclic shift and measure accuracy according to this shift (see appendix F). As shown in Figure 6, the interventions induce the expected behavior on most tasks; moreover, their effectiveness increases with model scale, suggesting that larger models have more robust structured representations.
```

## Remarks

The source does not state a threshold in parameter count at which binding IDs appear; it says they are used by every sufficiently large model in the Pythia and LLaMA families, and that the interventions are less effective in smaller models (Section 5 and Figure 6).
