---
type: result
summary: "On Seesaw-cf, MEMIT changes model confidence about unrelated properties and alters bias across demographic groups in five language models."
rigor: empirical
provenance: published
source: "[[halevy2024flex]]"
locator: "Abstract, Sections 4.1, 4.2 and 5, and Tables 4 and 6"
assumes: ["[[Seesaw-cf]]", "[[MEMIT]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
excludes: ["[[Preservation of unrelated associations under a factual edit]]"]
about: ["[[Editing a fact and its consequences]]"]
review: draft
---

On [[Seesaw-cf]], [[MEMIT]] editing one property of a subject changes the model's predictions about another property of that subject and about the same property for other subjects. Across GPT-J (6B), Llama 2 (7B), Llama 2-chat (7B), Mistral (7B) and Mistral-instruct (7B), the mean change in accuracy of predicting a second property after editing the first with MEMIT is minus 0.05, minus 0.17, minus 0.01, minus 0.17 and minus 0.16 (Table 4); field of work is particularly affected after editing birth, gender or citizenship. Cross-subject, the edited models become less confident in the correct attributes of certain demographic groups, in particular Asian and African subjects. The paper also reports more sexism after gender edits and more xenophobia, racism, classism and religious content in open-ended descriptions after citizenship edits.

```quote
Weight-based model editing methods update the parametric knowledge of language models post-training. However, these methods can unintentionally alter unrelated parametric knowledge representations, potentially increasing the risk of harm.
In this work, we investigate how weight editing methods unexpectedly amplify model biases after edits. We introduce a novel benchmark dataset, Seesaw-cf, for measuring bias amplification of model editing methods for demographic traits such as race, geographic origin, and gender. We use Seesaw-cf to examine the impact of model editing on bias in five large language models. Our results demonstrate that edited models exhibit, to various degrees, more biased behavior for certain demographic groups than before they were edited, specifically becoming less confident in properties for Asian and African subjects. Additionally, editing facts about place of birth, country of citizenship, or gender has particularly negative effects on the model’s knowledge about unrelated properties, such as field of work, a pattern observed across multiple models.
```

## Method

Seesaw-cf contains 3,516 edits across five biographical properties, with cross-subject and cross-property cloze prompts and open-ended subject descriptions. For cross-property tests, the model is correct when the most likely completion for the second property is its correct attribute, and Table 4 reports the change in this accuracy after editing the first property with MEMIT. For cross-subject tests, the paper compares the probability of the correct attribute with that of the edited-to alternative before and after editing, and stratifies the change by race, geographic origin and gender. The paper also evaluates fine-tuning and MEND on GPT-J and reports bias effects there; this note's numbers are for MEMIT across the five models.

## Remarks

The result is about edits of biographical facts in English from Seesaw-cf and the five models tested; the source notes that its subjects are mostly white men before balancing and that its edits include synthetic counterfactuals. It shows that editing one association can change predictions about unrelated associations, but does not give a condition that separates which associations will change.
