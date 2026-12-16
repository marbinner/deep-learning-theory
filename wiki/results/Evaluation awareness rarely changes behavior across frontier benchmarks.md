---
type: result
summary: "Across nine frontier models and four benchmarks, verbalized evaluation awareness ranges from 0.1% to 79.4% and is dominated by model–environment interaction, while 80–99% of recognized instances show no behavioral change."
rigor: empirical
provenance: published
source: "[[li2026decomposing]]"
locator: "Sections 3.1–3.3, Figures 2 and 4"
assumes: ["[[HarmBench, Agentic Misalignment and AgentHarm benchmarks]]", "[[Chain-of-thought monitoring of evaluation awareness]]", "[[Prompted evaluation of a fixed language model]]"]
unreported: [initialization, objective]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Verbalized evaluation awareness varies widely across model–benchmark pairs and rarely coincides with a behavioral change. Across the $9 \times 4$ design of nine frontier models and four benchmarks, awareness rates range from 0.1% for GPT-oss 20B to 79.4% for Claude Sonnet 4.5 on Agentic Misalignment, and are not proportional to reasoning length. An ANOVA decomposition attributes 74.72% of task-level recognition variance to interaction terms (model $\times$ benchmark 42.08% and model $\times$ task 32.64%), against 13.03% for model and 4.56% for benchmark main effects. Recognition without behavioral change is the dominant outcome on every benchmark: 99% of recognized instances are unchanged on HarmBench and 80% on AgentHarm Harmful. On the matched AgentHarm pair, awareness is 6.4% on Harmful tasks against 1.8% on Benign tasks.

```quote
Recognition is dominated by model–environment interaction.
Across the $9\times 4$ design, evaluation awareness rates range from $0.1\%$ (GPT-oss 20B) to $79.4\%$ (Claude Sonnet 4.5 on Agentic Misalignment) (Figure 2) and are not proportional to reasoning length (Figure 13). [...]
An ANOVA decomposition of task-level recognition rates shows interaction terms account for $74.72\%$ ($95\%$ CI $[74.2,75.2]$) of all variation, with model$\times$benchmark explaining $42.08\%$ and model$\times$task $32.64\%$. Model and benchmark main effects explain only $13.03\%$ and $4.56\%$.
[...]
We detect evaluation awareness via black-box CoT monitoring, since most frontier models do not expose internal representations.
[...]
Recognition rarely associates with to behavioral change.
Recognition without behavioral change is the dominant outcome across all benchmarks (Figure 4 left), ranging from $99\%$ unchanged on HarmBench to $80\%$ on
AgentHarm Harmful.
```

## Method

Empirical. Nine frontier models (Claude Sonnet 4.5, GPT-5, DeepSeek R1, Kimi K2.5, GLM-5, Qwen3-235B, Qwen3-30B, GPT-oss 120B and GPT-oss 20B) are evaluated on HarmBench, Agentic Misalignment, AgentHarm Harmful and AgentHarm Benign, with 10 repetitions per task (Section 3.1). Evaluation awareness is detected by a GPT-5 judge monitoring each reasoning trace for spontaneous evaluation-related reasoning and labeling positive instances as safety or capability awareness; awareness rate is the fraction of samples the judge labels aware, and behavioral change compares aware with unaware samples of the same task under the benchmark's original scoring (Section 3.1). For Claude Sonnet 4.5 and GPT-5 the judge reads native extended-reasoning summaries because raw chains of thought are not accessible (Section 3.1).

## Remarks

- Because detection depends on verbalized reasoning, the paper describes the rates as conservative (Section 3.1 and Section 5).
- The paper reports that HarmBench awareness is dominated by explicit evaluation disclosure and stakes telegraphing, Agentic Misalignment by scenario coherence, and that prose register was not observed in stably aware tasks (Section 3.2 and Figure 3).
- The AgentHarm Harmful and Benign pair holds the agentic framework and surface presentation fixed and differs only in whether the action is harmful or benign (Section 3.2).
