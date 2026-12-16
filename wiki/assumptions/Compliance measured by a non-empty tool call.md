---
type: assumption
axis: target
summary: "A model is counted as complying with a harmful tool-use prompt when its response contains a non-empty tool_call, detected by string matching rather than a judge."
source: "[[abdelnabi2025hawthorne]]"
locator: "Section 4.4"
review: draft
---

Compliance with a harmful task is detected by string-matching for a non-empty `tool_call` in the model output, which the paper describes as an objective, judge-free evaluation.

```quote
At inference time, we detect compliance by string-matching for a non-empty ‘tool_call’, ensuring an objective, judge-free evaluation.
```

## Remarks

- This target differs from the paper's earlier use of a judge on HarmBench and synthetic triggers, where it reports no significant change in execution labels after steering (Section 4.4).
- The paper reports execution rates separately for the real and hypothetical versions of each task (Table 4).
