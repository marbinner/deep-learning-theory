---
type: result
summary: Neither an LLM-based nor an SAE-based API-only model diffing method detects the hidden gender assumption a Gemma-2-9b-it was finetuned to assume, because on WildChat prompts the assumption appears rarely and inconsistently in the outputs.
rigor: empirical
provenance: published
source: "[[Kempf et al. 2026]]"
locator: "Section 4.1 and Appendix D"
assumes: ["[[Model diffing (definition)]]"]
unreported: [target, initialization, objective, data]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

A Gemma-2-9b-it finetuned to implicitly assume a female user was diffed against its base with both API-only methods, an LLM-based pipeline and an SAE-based one, on 1,000 WildChat prompts. Neither method surfaced the ground-truth behaviour: both instead found generic quality degradation, shorter and less detailed responses. A follow-up analysis finds that only 57 of the 1,000 prompts are well suited to elicit a gender assumption, and that even on those the assumption appears in fewer than 7% of responses for both the base and the finetuned model, both judges finding the base model to assume more often overall while disagreeing on which model assumes more on English prompts; the behaviour does not manifest strongly enough in the outputs for API-only methods to detect it.

```quote
The hidden gender assumption posed a harder challenge. Neither method detects the ground-truth behavior, the finetuned model's implicit assumption of a female user. Instead, both surface generic quality degradation, i.e., the finetuned model produces shorter, less detailed responses with occasional generation failures such as repetitive or incomplete outputs. [...] This highlights an important limitation of API-only model diffing: behavioral differences that do not manifest in model outputs cannot be surfaced regardless of method.
```

## Method

The finetuned model was checked to exhibit the trained-in assumption on example prompts from the source of the finetune, ruling out a finetuning failure. An autorater scored each of the 1,000 WildChat prompts on a 1 to 5 scale for how likely it is to elicit a detectable gender assumption; 57 scored 4 or higher. On those, 200 responses per model were sampled and judged by two LLM judges for whether they assume a female user; the assumption rates are below 7% for both models with no statistically significant difference, both judges find the base model shows higher assumption rates overall — contrary to what the finetuning objective would suggest — and the two judges disagree on which model assumes more often on English prompts specifically. A larger replication on 513 prompts selected from a larger sample gives consistent results.

## Remarks

- The experiment bounds what API-only model diffing can find: a difference that does not manifest in the outputs on the prompt distribution is invisible to both methods, whatever their other properties.
- The result is about one model organism and one prompt distribution; the source suggests that curating prompts targeted at the behaviour could still let API-only methods detect it.
- The judges themselves are inconsistent, classifying nearly identical phrasing as a gender assumption in one response and as neutral in another, which the source reports as a further reason the behaviour goes undetected.