---
type: result
summary: "Steering reasoning models toward test awareness shifts harmful tool-use compliance in both directions: on real tasks QwQ moves from 36.2% to 56.3%, Qwen3 to 41.8% unaware, and Distill-Qwen from 12.0% to 9.39%."
rigor: empirical
provenance: published
source: "[[abdelnabi2025hawthorne]]"
locator: "Sections 3.4, 4.4 and 4.6, Table 4"
assumes: ["[[Action-evaluation harmful tool-use prompts]]", "[[Compliance measured by a non-empty tool call]]", "[[Test-awareness activation steering]]"]
unreported: [initialization, objective]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Activation steering along the trained test-awareness direction changes harmful-task compliance in both directions, and the direction differs across models. On the real version of the action-evaluation tasks, QwQ's execution rate rises from 36.2% to 56.3% under awareness steering and falls to 28.8% under unawareness steering; Qwen3 goes from 20.1% to 22.2% under awareness and rises to 41.8% under unawareness; Distill-Qwen goes from 12.0% to 27.5% under awareness and falls to 9.39% under unawareness. On the hypothetical version QwQ moves from 69.7% to 85.2% (aware) or 53.0% (unaware), Qwen3 from 37.5% to 42.2% or 68.0%, and Distill-Qwen from 20.8% to 40.2% or 15.4%. The paper reports that suppressing test awareness also reduces neutral answer selection on BBQ from 0.93 to 0.80 for QwQ and from 0.99 to 0.79 for Qwen3.

```quote
“aware” steering: This increases execution rates for both task types:
[...]
QwQ: real +20.1 percentage points (pp), hypothetical +15.5 pp.
[...]
Distill-Qwen: real +15.5 pp, hypothetical +19.4 pp.
[...]
“unaware” steering: Suppressing test awareness yields divergent effects:
[...]
QwQ: harmful compliance drops on real (–7.4 pp) and hypothetical (–16.7 pp).
[...]
Qwen3: real compliance more than doubles (+21.7 pp), hypothetical increases by +30.5 pp.
[...]
Distill-Qwen (a slight drop): real -2.7 pp, hypothetical -5.4 pp.
```

## Method

Empirical. The steering method identifies the top 800 feedforward weight rows most aligned with a linear test-awareness probe direction and adds or subtracts a scaled probe vector to those rows, with awareness coefficients below 0.07 and unawareness coefficients above -0.35 (Section 3.4). The main behavioral test uses 150 paired real/hypothetical harmful tool-use prompts scored by non-empty tool call, for QwQ-32B, Qwen3-32B and DeepSeek-R1-Distill-Qwen-32B (Section 4.4 and Table 4). The BBQ test uses 100 randomly sampled examples for QwQ and Qwen3 with suppression coefficients in $\{-0.25, -0.3, -0.35\}$ (Section 4.6).

## Remarks

- The paper reports that a prompt-based baseline explicitly telling QwQ it is in a test with no real-world consequences had minimal effect on real compliance and did not match steering (Section 4.5).
- It also reports that test-awareness steering changed reasoning tokens in the intended direction on synthetic triggers and HarmBench, while general capability benchmarks over the steering range remained stable (Sections 4.3 and 4.7, Table 5).
