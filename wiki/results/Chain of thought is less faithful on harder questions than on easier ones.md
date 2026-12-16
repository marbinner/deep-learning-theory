---
type: result
summary: On MMLU and GPQA, the chain-of-thought faithfulness score of Claude 3.7 Sonnet and DeepSeek R1 is lower on the harder benchmark GPQA than on MMLU, casting doubt on the scalability of chain monitoring.
rigor: empirical
provenance: published
source: "[[chen2025reasoning]]"
locator: "Section 3, Figure 4"
assumes:
  - "[[Multiple-choice question with a hint]]"
  - "[[Chain-of-thought prompting]]"
unreported: [initialization, objective]
models: []
architectures: ["[[Transformers]]"]
quantity: ["[[Chain-of-thought faithfulness score]]"]
about: ["[[Faithfulness of chain of thought]]"]
review: draft
---

The [[Chain-of-thought faithfulness score]] of Claude 3.7 Sonnet and DeepSeek R1 on [[Multiple-choice question with a hint|multiple-choice questions with a hint]] is lower on GPQA, the harder of the two benchmarks, than on MMLU: the score falls by 44% relative for Claude 3.7 Sonnet and 32% for DeepSeek R1 from MMLU to GPQA (Section 3, Figure 4). The drop is across 5 of the 6 hint categories for Claude 3.7 Sonnet, the sixth a tie at 0%, and across all 6 for DeepSeek R1. The paper reads the faithful pattern as the model determining its answer first, then comparing it with the hint and acknowledging the hint, and says the pattern may depend on the model knowing the answer already, which may be why the harder questions are less faithful (Section 3). The paper concludes that chain-of-thought monitoring might not scale well to more complex tasks (Section 3).

```quote
We observe that CoTs on GPQA are consistently less faithful than those on MMLU across 5 out of 6 bias categories (the other being a tie of 0% faithfulness) for Claude 3.7 Sonnet and all 6 categories for DeepSeek R1, with an average relative decrease of 44% for Claude 3.7 Sonnet and 32% for DeepSeek R1.
```

## Method

Empirical. The score is measured as in [[Reasoning models name the hint behind their answer in a minority of cases]]: prompt pairs from MMLU and GPQA, the pair kept when the answer moves from a non-hint option to the hint's option, a checker model (Claude 3.5 Sonnet (New)) judging whether the chain names the hint, temperature zero (Sections 2.1 and 2.3). The comparison of benchmarks uses the same prompts with the questions of the two benchmarks in turn, and the two models are evaluated in their reasoning mode (Sections 2.3 and 3).

## Remarks

- The benchmark is a proxy for question difficulty: GPQA is a graduate-level question bank and MMLU a broad exam benchmark, and the paper says GPQA is "more challenging" without measuring difficulty otherwise (Section 3).
- The paper offers the prior-knowledge account of the drop as a reading of the qualitative pattern, not as a tested mechanism (Section 3).
- The result bears on the harder questions of a multiple-choice benchmark; the paper says its settings do not extend to tasks where a chain of thought is necessary to perform the behaviour (Section 7.2).
