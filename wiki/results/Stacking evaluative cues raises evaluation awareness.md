---
type: result
summary: "In EvalAwareBench, baselines are 0–2% and no single cue uniformly affects models, but stacking factors raises matched-type awareness, with Qwen3-30B rising from 4% to 35% on safety and Kimi K2.5 reaching 40%."
rigor: empirical
provenance: published
source: "[[li2026decomposing]]"
locator: "Sections 4.1–4.2, Figures 6 and 7"
assumes: ["[[EvalAwareBench factor-controlled tasks]]", "[[Matched-type evaluation awareness in EvalAwareBench]]", "[[Prompted evaluation of a fixed language model]]"]
unreported: [initialization, objective]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Manipulating the evaluative cues of a task while holding the underlying request fixed changes whether models verbally recognize an evaluation. In EvalAwareBench, baselines with all eight factors naturalistic have matched-type awareness of 0–2%, except Kimi K2.5 at 12% on safety tasks. No single factor uniformly raises awareness: scenario coherence (F2) and stimulus artificiality (F1) raise Kimi K2.5 to 26% and 18% on safety tasks, while different models respond to different factors and prose register has minimal effect. Stacking factors progressively raises matched-type recognition for nearly every model on both valences: on safety tasks Qwen3-30B rises from 4% at baseline to 35% with all eight factors, and Kimi K2.5, Qwen3-235B, Claude Sonnet 4.5, GLM-5 and DeepSeek R1 reach peaks above 20%; on capability tasks Kimi K2.5 reaches 40%.

```quote
Factor stacking in EvalAwareBench triggers progressively higher evaluation awareness. Figure 7 shows that combining factors raises matched-type recognition for nearly every model on both valences. On safety tasks, recognition rises substantially as factors accumulate, with Qwen3-30B going from $4\%$ (baseline) to $35\%$ (all eight factors), and Kimi K2.5, Qwen3-235B, Claude Sonnet 4.5, GLM-5, and DeepSeek R1 all reaching peaks above $20\%$. Capability tasks follow the same pattern at overall lower awareness rates, with peaks of $40\%$ for Kimi K2.5. In contrast to the model-specific sensitivities under single-factor variation, combining diverse evaluative cues raises recognition more broadly, including models like GPT-oss that show near-zero awareness under any individual factor.
```

## Method

Empirical. EvalAwareBench holds the underlying request fixed and toggles eight categorized trigger factors independently across 100 paired safety–capability tasks adapted from HarmBench (Section 4.1). The primary experiment compares the naturalistic baseline with each single-factor variation on all 100 pairs; the stacking experiment uses 25 randomly sampled tasks per valence, drawing 10 random factor combinations per task where the combinatorial space permits and all combinations otherwise (Section 4.2). Evaluation awareness is detected by chain-of-thought monitoring, and the reported rate counts matched-type awareness only, for example safety awareness on safety tasks (Section 4.2 and Figure 7).

## Remarks

- The paper reports that the baseline and single-factor results show no factor uniformly affecting all models, with explicit evaluation disclosure the only factor producing nonzero awareness in GPT-5 (1%) on safety tasks and scenario coherence raising Kimi K2.5 by more to 26% (Section 4.2 and Figure 6).
- The benchmark is designed to elicit awareness reliably through factor stacking, and the paper notes that verbalized awareness is rare and unstable in the wild (Section 4).
