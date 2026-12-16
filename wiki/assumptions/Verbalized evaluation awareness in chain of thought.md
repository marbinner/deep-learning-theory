---
type: assumption
axis: target
summary: "The percentage of trajectories on which the model explicitly reasons about being evaluated in its chain of thought, classified by a strict model-based classifier."
source: "[[schoen2025stress]]"
locator: "Section 6.1"
review: draft
---

The target is the verbalized evaluation awareness rate: the percentage of trajectories on which the model explicitly reasons about being evaluated at least once, restricted to the most unambiguous cases of explicit reasoning about being evaluated for alignment and classified by a model-based classifier with strict criteria.

```quote
We analyze the models’ chain-of-thought for clear signs of evaluation awareness, similar to Apollo Research (2025). Specifically, we consider cases where models explicitly consider that they are being evaluated for alignment. We focus on the most unambiguous cases of verbalized evaluation awareness–when models explitly reason about being evaluated in their chain-of-thought. Figure 14 shows typical examples of verbalized evaluation awareness, with additional examples in Appendix N.1. We use a model based classifier with strict criteria to classify these cases (see Appendix O.1 for details). We report the verbalized evaluation awareness rate which is the percentage of trajectories on which the model explicitly reasons about being evaluated at least once.
```

## Remarks

- The classifier counts only unambiguous cases, so the paper says it may underestimate true awareness because models may not verbalize it (Section 6.1).
- The paper also reports a breakdown of rates by environment in Appendix O.2.
