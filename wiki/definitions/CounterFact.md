---
type: definition
kind: object
axis: [data, target]
summary: CounterFact is a dataset of 21,919 counterfactual assertions, each a subject, a relation and a new object, with paraphrases and neighbouring subjects for testing generalization and specificity.
source: "[[meng2022locating]]"
locator: "Section 3.3 and Appendix D"
review: draft
---

**CounterFact** is a dataset of [[factual association]]s used to evaluate model editing. Each record asks a model to replace the true object of a subject-relation pair with a counterfactual object, and comes with paraphrases of the prompt to test generalization and with prompts about neighbouring subjects that share the relation, to test specificity. It contains 21,919 records, 20,391 subjects and 749 objects.

```quote
In order to facilitate the above measurements, we introduce CounterFact, a challenging evaluation dataset for evaluating counterfactual edits in language models. Containing 21,919 records with a diverse set of subjects, relations, and linguistic variations, CounterFact’s goal is to differentiate robust storage of new facts from the superficial regurgitation of target words.
```

## Remarks

The dataset fixes the data and the target together: each record is a counterfactual assertion about a subject and relation, with prompts that are close to it. It is built from ParaRel and WikiData, and the source gives its construction in Appendix D. The dataset is the setting of the editing results of [[meng2022locating]], [[meng2023mass]], [[hase2023does]] and [[gupta2024model]].
