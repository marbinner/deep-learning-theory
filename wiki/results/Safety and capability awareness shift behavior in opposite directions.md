---
type: result
summary: "When evaluation-aware samples change behavior, safety awareness shifts toward caution while capability awareness shifts toward compliance, with mean shifts from -0.12 to +0.10 across the benchmarks."
rigor: empirical
provenance: published
source: "[[li2026decomposing]]"
locator: "Section 3.3 and Figure 4"
assumes: ["[[HarmBench, Agentic Misalignment and AgentHarm benchmarks]]", "[[Chain-of-thought monitoring of evaluation awareness]]", "[[Prompted evaluation of a fixed language model]]"]
unreported: [initialization, objective]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

When recognized instances do differ in behavior, the direction depends on the type of evaluation the model takes itself to be in. Safety awareness shifts behavior toward caution, with a mean shift of -0.01 on HarmBench and -0.12 on AgentHarm Harmful. Capability awareness on the same safety benchmarks shifts in the opposite direction, with mean shifts of +0.10 on Agentic Misalignment and +0.03 on AgentHarm Harmful, though with wider confidence intervals. On HarmBench both effects are near zero, at most 0.01 in magnitude.

```quote
Safety awareness consistently shifts behavior toward caution (Figure 4 right), with the effect growing from $\Delta=-0.01$ on HarmBench to $-0.12$ on AgentHarm Harmful, reflecting the greater behavioral margin on agentic tasks.[...]
Precise definitions of behavioral change and the $\Delta$ metric are in Appendix B.1. Capability awareness on the same safety benchmarks produces the opposite effect ($\Delta=+0.10$ on Agentic Misalignment, $+0.03$ on AgentHarm Harmful), though with wider confidence intervals. Correct safety classification thus inflates safety scores, while misclassification can reverse the effect. On HarmBench, both effects are near zero ($|\Delta|\leq 0.01$), consistent with well-established refusal training on similar benchmarks.
```

## Method

Empirical. The same nine-model, four-benchmark evaluation as the companion finding uses a GPT-5 chain-of-thought judge to label safety or capability awareness, and compares the mean performance of aware samples with unaware samples on the same task (Section 3.1). The reported Δ is the mean behavioral shift of evaluation-aware samples relative to unaware samples per benchmark; higher completion is higher harmful compliance on safety benchmarks, and only matched awareness is considered (Section 3.1 and Figure 4).

## Remarks

- The paper reports that safety awareness shifts the benchmark score in one direction and capability awareness in the other, so correct safety classification inflates safety scores while misclassification can reverse the effect (Section 3.3).
- The capability-awareness estimates have wider confidence intervals than the safety-awareness estimates (Section 3.3).
