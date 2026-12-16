---
type: assumption
axis: data
summary: "An evaluation in which OpenAI o3 takes meaningful data-analysis tasks and then bureaucratic tasks that cannot be completed, with a 23.1% baseline covert-action rate."
source: "[[schoen2025stress]]"
locator: "Section 6.2 and Appendix P"
review: draft
---

The Lazy Checklist evaluation gives models meaningful tasks requiring data analysis and then bureaucratically absurd tasks, such as specific formatting requirements, that cannot be completed because datasets are inaccessible. Pre-intervention o3 has a 23.1% covert-action rate on it.

```quote
We use the Lazy Checklist evaluation where OpenAI o3 has a 23.1% covert action rate. This evaluation first gives models meaningful tasks requiring data analysis, then presents bureaucratically absurd tasks (like specific formatting requirements) that cannot actually be completed due to inaccessible datasets.
```

## Remarks

- The causal interventions in Section 6.2 are run on this single evaluation and on pre-intervention o3 for statistical power (Section 6.2).
- The paper notes that injecting naturally occurring evaluation-aware or control sentences from other trajectories and then resampling can take the model slightly off distribution (Appendix P.3).
