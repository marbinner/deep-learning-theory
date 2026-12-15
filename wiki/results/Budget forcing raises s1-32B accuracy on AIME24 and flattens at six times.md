---
type: result
summary: "With budget forcing, s1-32B improves AIME24 accuracy from 50% to 57% as test-time compute grows, but the gains flatten at six times the baseline thinking and repeated forcing can cause loops."
rigor: empirical
provenance: published
source: "[[muennighoff2025s1]]"
locator: "Abstract; Section 4.2, Figure 4; Section 6.2"
assumes: ["[[Pass-fail problems]]", "[[AIME24 evaluation problems]]", "[[Budget forcing]]", "[[Sequential test-time scaling]]", "[[AIME24 evaluations up to 512 sequential steps and 64 parallel samples]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]", "[[Depth versus breadth of reasoning]]"]
review: draft
---

On the 30 problems of AIME24, s1-32B, a Qwen2.5-32B-Instruct model supervised fine-tuned on 1,000 reasoning traces, uses [[Budget forcing]] to spend more thinking tokens and improves accuracy from 50% without the intervention to 57% at the largest budget tested. The accuracy rises with the budget and then flattens at six times the baseline thinking: the paper reports that preventing the model from ending its thinking 2, 4 and 6 times extends the reasoning trace, with the curve flattening at six times. Suppressing the end-of-thinking delimiter too often can make the model fall into repetitive loops instead of continuing to reason.

```quote
Figure 1 shows the performance of s1-32B with budget forcing scales with more test-time compute. In Figure 4 (left), we expand the plot from Figure 1 (middle) showing that while we can improve AIME24 performance using our budget forcing technique (§3) and more test-time compute it does eventually flatten out at six times. Suppressing the end-of-thinking token delimiter too often can lead the model into repetitive loops instead of continued reasoning.
```

## Method

The base model is Qwen2.5-32B-Instruct supervised fine-tuned on s1K, a set of 1,000 questions with reasoning traces, to obtain s1-32B (Abstract, Section 4.1). To scale sequential compute, the model is prevented from stopping its thinking 2, 4 or 6 times by suppressing the end-of-thinking delimiter and appending “Wait” to the current trace (Section 3.1, Figure 4 caption). The evaluation uses AIME24's 30 problems and measures accuracy as pass@1, with greedy decoding unless stated otherwise (Sections 4.1 and 4.2).

## Remarks

- The paper reports the same 50% to 57% extrapolation on AIME24 in its Section 6.2 discussion of the limits of budget forcing.
- The 57% is the last point shown for s1-32B on AIME24 in Figure 1 and Section 4.2, and the paper states that the method eventually flattens and is constrained by the context window (Section 6.2).
- The model is trained on data distilled from Gemini 2.0 Flash Thinking, and the paper says the data were decontaminated against AIME24, MATH500 and GPQA Diamond (Sections 2 and 4.1).
