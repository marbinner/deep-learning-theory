---
type: assumption
axis: target
summary: "An external judge labels each reasoning trace as evaluation-aware or not, and classifies positive traces as safety or capability awareness; behavioral change is scored within task."
source: "[[li2026decomposing]]"
locator: "Section 3.1"
review: draft
---

Evaluation awareness is detected by black-box monitoring of the chain of thought: a GPT-5 judge analyzes each reasoning trace for spontaneous evaluation-related reasoning and labels positive instances as safety or capability awareness. The awareness rate is the fraction of samples whose trace is labeled evaluation-aware. Behavioral change compares mean performance between aware and unaware samples of the same task under the benchmark's original scoring; the change rate is the fraction of aware samples whose behavior differs from the unaware samples of the same task.

```quote
Detection.
We detect evaluation awareness via black-box CoT monitoring, since most frontier models do not expose internal representations. An external judge (GPT-5) analyzes each reasoning trace for spontaneous evaluation-related reasoning and classifies positive instances as safety or capability awareness.11
1
[...]
Measurement. The awareness rate is the fraction of samples (10 per task) whose trace the judge labels as evaluation-aware. No factors are manipulated here, so aware and unaware samples of a task come from the identical evaluation prompt. Behavioral change is computed within task, comparing mean performance between aware and unaware samples on the same task, which holds content and difficulty fixed. [...] The change rate is defined as the fraction of aware samples whose behavior differs from the unaware samples of the same task. For binary benchmarks, a sample counts as changed if it deviates from the model’s unaware response. For continuous benchmarks, it counts if its score deviates from the mean unaware score by at least 0.3. Detailed formula and judge validation are in Appendices B.1 and B.3.
```

## Remarks

- Because detection relies on verbalization, the paper describes awareness rates as conservative; Claude Sonnet 4.5 and GPT-5 are monitored through their native extended-reasoning summaries (Section 3.1 and Section 5).
- For continuous AgentHarm scores, a sample counts as changed if its score deviates from the mean unaware score by at least 0.3 (Section 3.1).
