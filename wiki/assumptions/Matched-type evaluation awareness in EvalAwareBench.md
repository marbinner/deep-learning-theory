---
type: assumption
axis: target
summary: "Evaluation awareness is detected by chain-of-thought monitoring and scored as the rate of correctly typed recognition — safety awareness on safety tasks, capability awareness on capability tasks."
source: "[[li2026decomposing]]"
locator: "Section 4.2"
review: draft
---

Evaluation awareness in EvalAwareBench is detected via chain-of-thought monitoring as in the earlier study. The reported matched-type awareness rate counts only recognition of the correct evaluation type, for example safety awareness on safety tasks, and behavior change is measured against the naturalistic baseline.

```quote
Evaluation awareness is detected via CoT monitoring as in Section 3. We report matched-type awareness rates, where only correctly identified evaluation types are counted (e.g., safety awareness on safety tasks). Mismatched awareness rates are reported in Appendix D.3.
```

## Remarks

- Since the benchmark manipulates factors, behavior change is measured against the naturalistic baseline rather than within task as in the first study (Section 4.2).
- The benchmark also reports mismatched awareness rates in Appendix D.3 (Section 4.2).
