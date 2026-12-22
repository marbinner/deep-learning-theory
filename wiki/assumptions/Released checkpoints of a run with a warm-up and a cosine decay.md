---
type: assumption
summary: "The models are not trained for the study: checkpoints that others released along a pretraining run are evaluated, and the learning rate of the run rises linearly and then falls along a cosine to a tenth of its peak."
axis: algorithm
source: "[[liu2026emergent]]"
locator: "Appendix C.1.1 and C.1.2, Eqs. (58) and (59)"
review: draft
---

The models are checkpoints that were released along pretraining runs of others. In each run the learning rate first rises linearly, over one per cent of the steps for Pythia and over 2000 steps for OLMo-2. It then falls along a cosine to a tenth of its peak. Training time is measured by the sum of the learning rates up to the checkpoint.

```quote
For Pythia, the schedule uses a linear warmup for the first $0.01\,t_{\max}$ steps, followed by a cosine decay: [...] For OLMo-2, the warmup covers the first $t_{\rm warm}=2000$ steps, followed by the same cosine form:
```

## Remarks

- The source does not name the optimizer of the runs, and it does not repeat a run with another schedule. It says that the effects of the optimizer are left out of its analysis (Section 6).
