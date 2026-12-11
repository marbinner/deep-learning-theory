---
type: assumption
axis: algorithm
summary: The run is trained by the Adam optimizer with a cosine decay of the learning rate to a tenth of its maximum.
source: "[[muennighoff2023scaling]]"
locator: "Section 4 and Appendix S"
implies: ["[[Adam]]", "[[Cosine decay]]"]
review: draft
---

The training run uses the [[Adam]] optimizer, with the learning rate raised over a warm-up and then decayed along a cosine curve, ten times down from its maximum, over the course of the run.

```quote
Following [42] we use cosine learning rate schedules that decay 10$\times$ over the course of training for each model (different schedules led to different estimates in [46]). [...] All models are trained in bfloat16 precision using the Adam optimizer [48] with $eps=1e-8$, $beta1=0.9$.
```

## Remarks

- The source gives the warm-up as 1 per cent of the tokens, the maximum learning rate as 2e-4 and its final value as 2e-5, a batch size of 256 to 1024 depending on the model size, a dropout rate of 0.1 and a weight decay of 0.1 (Appendix S). These numbers are the settings of one experiment, and the condition is the pair of choices that the part of the setup fixes: the optimizer and the shape of the schedule.
- The condition is one condition on the algorithm rather than two, because a run that meets it meets both [[Adam]] and [[Cosine decay]]; it is the pair that the runs of the source share.
