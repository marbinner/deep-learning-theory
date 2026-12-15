---
type: result
summary: "On AIME24, s1-32B with budget forcing is not caught by majority voting on the base Qwen2.5-32B-Instruct model, although the two sides also differ by fine-tuning on 1,000 samples."
rigor: empirical
provenance: published
source: "[[muennighoff2025s1]]"
locator: "Section 4.2, Figure 4"
assumes: ["[[Pass-fail problems]]", "[[AIME24 evaluation problems]]", "[[Budget forcing]]", "[[Majority voting]]", "[[AIME24 evaluations up to 512 sequential steps and 64 parallel samples]]"]
uses: ["[[Sequential test-time scaling]]", "[[Repeated sampling from a language model]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]", "[[Depth versus breadth of reasoning]]"]
review: draft
---

On AIME24, the paper compares s1-32B with [[Budget forcing]] against majority voting over independent samples of the base Qwen2.5-32B-Instruct model. Across 2, 4, 8, 16, 32 and 64 samples, scaling the base model by [[Majority voting]] does not catch up with the accuracy of s1-32B with budget forcing. The paper reads this as validating its intuition that sequential scaling is more effective than parallel scaling.

```quote
In Figure 4 (right), we show that after training Qwen2.5-32B-Instruct on our 1,000 samples to produce s1-32B and equipping it with the simple budget forcing technique, it operates in a different scaling paradigm. Scaling test-time compute on the base model via majority voting cannot catch up with the performance of s1-32B which validates our intuition from §3 that sequential scaling is more effective than parallel.
```

## Method

s1-32B is Qwen2.5-32B-Instruct supervised fine-tuned on 1,000 reasoning traces (Section 4.1). For the parallel baseline, the paper runs 64 evaluations for each sample of Qwen2.5-32B-Instruct at temperature 1 and reports majority voting across 2, 4, 8, 16, 32 and 64 of them (Figure 4 caption). For the sequential side, it uses s1-32B with budget forcing and increasing test-time compute. Both are evaluated on the 30 problems of AIME24.

## Remarks

- The sequential side is fine-tuned on s1K (s1-32B), while the parallel side uses the base Qwen2.5-32B-Instruct model.
- The parallel baseline uses majority voting at temperature 1, whereas the sequential results are evaluated greedily unless stated otherwise (Figure 4 caption, Section 4.1).
- The paper says that it trains s1-32B on data distilled from Gemini 2.0 Flash Thinking and decontaminates the training data against AIME24 (Sections 2 and 4.1).
