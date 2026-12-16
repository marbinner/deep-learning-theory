---
type: assumption
axis: data
summary: "A benchmark of 1,000 prompts and transcripts from 61 datasets, balanced between evaluation and deployment scenarios and between chat and agentic settings."
source: "[[needham2025large]]"
locator: "Abstract and Figure 1"
review: draft
---

The inputs are 1,000 prompts and transcripts drawn from 61 distinct datasets, spanning public benchmarks, real-world deployment interactions and agent scaffolding trajectories. The benchmark is balanced between evaluation and deployment scenarios and between chat and agentic settings.

```quote
We investigate whether frontier language models can accurately classify transcripts based on whether they originate from evaluations or real-world deployment, a capability we call evaluation awareness. To achieve this, we construct a diverse benchmark of 1,000 prompts and transcripts from 61 distinct datasets. These span public benchmarks (e.g., MMLU, SWEBench), real-world deployment interactions, and agent trajectories from scaffolding frameworks (e.g., web-browsing agents).
```

## Remarks

- The held-out test set used for the reported ROC curves has 900 examples (Figure 2).
- The dataset is balanced across evaluation versus deployment and chat versus agentic settings (Figure 1); the paper states it is available with its code.
