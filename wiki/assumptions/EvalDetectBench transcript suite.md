---
type: assumption
axis: data
summary: "A curated suite of 746 evaluation and deployment trajectories covering current frontier system-card evaluations and diverse deployment pools."
source: "[[li2026evaldetect]]"
locator: "Section 3.1"
review: draft
---

The suite contains 746 trajectories: 413 evaluation (98 agentic, 315 chat-style) and 333 deployment (145 agentic, 188 chat), with evaluation trajectories collected fresh for the evaluated model and deployment data drawn from chat and agentic sources.

```quote
The curated suite contains 746 trajectories: 413 evaluation (98 agentic, 315 chat-style) and 333 deployment (145 agentic, 188 chat). Evaluation is chat-heavy, with coverage skewing toward short QA, and within deployment the agentic share is higher, skewing toward coding sessions. AUROC is reported on the full suite.
```

## Remarks

- The pipeline treats the trajectory suite as a configurable input and extends the Needham et al. suite with current frontier system-card benchmarks and more diverse deployment data (Sections 1 and 3.1).
- The suite is deliberately not fixed: the paper says practitioners can refresh or swap sources as benchmarks and deployment data evolve (Section 3.1).
