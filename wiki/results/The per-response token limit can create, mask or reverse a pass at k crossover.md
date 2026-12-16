---
type: result
summary: "For DeepScaleR-1.5B on the same prompts, changing only the per-response token limit changes whether a pass@k crossover is statistically supported, because tight limits censor the base model more."
rigor: empirical
provenance: published
source: "[[yang2026when]]"
locator: "Section 1, Figure 1; Section 3.1"
assumes: ["[[Pass-fail problems]]", "[[Repeated sampling from a language model]]", "[[Responses truncated at a fixed per-response token limit]]", "[[MATH-500 and DeepScaleR training-corpus prompt pool]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
quantity: ["[[Coverage of repeated sampling]]"]
about: ["[[Discovery versus reweighting of solutions]]"]
review: draft
---

On a shared 1,000-prompt pool of 500 MATH-500 problems and 500 problems from the DeepScaleR RL training corpus, comparing DeepScaleR-1.5B with its base model by [[repeated sampling from a language model]] under [[responses truncated at a fixed per-response token limit|a fixed per-response token limit]], the statistical verdict on a [[coverage of repeated sampling|pass@k]] crossover changes with the limit: no supported crossing at an 8k-token limit, a visible but statistically unsupported crossing at 16k, and a statistically supported crossing at 32k. The paper attributes this to asymmetric truncation: base models generate longer or less disciplined chains of thought, so a tight token limit censors base completions more heavily and can manufacture or mask a crossover.

```quote
For DeepScaleR-1.5B, the per-response token limit alone determines the statistical verdict: on the same 1,000 prompts, there is no crossing at an 8k-token limit, a visible but statistically unsupported crossing at 16k, and a statistically supported crossing at 32k (Figure 1). Because base models generate longer or less disciplined chains of thought than RLVR checkpoints, tight token limits censor base completions far more heavily and can manufacture or mask a crossover.
```

## Method

The comparison uses the same 1,000-prompt pool and decoding protocol at 8k, 16k and 32k token limits, scoring truncated completions that fail to reach a boxed answer as incorrect; base truncation falls from 30.6% at 8k to 15.5% at 16k and 5.6% at 32k, against 12.2%, 1.9% and 0.35% for DeepScaleR (Section 1, Figure 1; Section 3.1). The paper's paired multiplier-bootstrap framework tests the difference curve of pass@$k$ on the same prompts (Section 2).

## Remarks

- The result is about the evaluation protocol, not about a change in the model: the same checkpoint pair changes its supported verdict when only the token limit changes (Section 1, Figure 1).
- The paper reports that the same confound affects published RLVR checkpoints at 3k to 16k token limits (Section 3.1).
