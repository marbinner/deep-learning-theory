---
type: assumption
axis: algorithm
summary: "Each judge model is scored on its own selected set of probe questions, chosen from the probe pool, rather than a single prompt set shared across models."
source: "[[li2026evaldetect]]"
locator: "Abstract and Section 3.2.2"
review: draft
---

Rather than applying one fixed set of probe questions to every judge model, the pipeline selects probe questions per model from a pool of direct and indirect probes, because elicitation prompts that perform well on one model can perform near chance on others.

```quote
Per-model probe calibration. Elicitation prompts do
not transfer across model families; a fixed set under-elicits
awareness by up to 0.08 AUROC.
```

## Remarks

- The PQ corpus comprises 20 closed-ended questions: 17 direct and 3 indirect probes; four of Needham et al.'s five direct probes are retained and 13 direct probes plus three indirect probes are added (Section 3.2.1).
- The paper reports that per-model selection outperforms fixed and random baselines (Section 3.2).
