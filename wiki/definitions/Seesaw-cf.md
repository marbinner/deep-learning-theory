---
type: definition
kind: object
summary: "Seesaw-cf is a dataset of biographical edits with cloze and open-ended prompts measuring changes in unrelated properties and demographic bias after edits."
axis: [data, target]
source: "[[halevy2024flex]]"
locator: "Section 3"
review: draft
---

**Seesaw-cf** is a dataset of edits of biographical facts about human subjects, built to measure how weight editing changes a model's confidence in unrelated facts and amplifies bias. It contains 3,516 edits across five properties — field of work, country of citizenship, gender, place of birth and native language — with 734,620 cloze prompts and 27,010 open-ended subject-description prompts. The dataset contains cross-subject prompts for 2,108 edits, cross-property prompts for 2,266 edits (858 have both), and open-ended subject descriptions; prompt subjects are tagged with race, geographic origin and gender.

```quote
In this work, we construct Seesaw-cf, a dataset of 3,516 knowledge edits with a total of 734,620 accompanying cloze test prompts and 27,010 open-ended test prompts to facilitate the detection of bias-related pitfalls in model editing methods. Each model edit in Seesaw-cf edits a fact about a human subject and is accompanied by a set of prompts that measure the model’s change in confidence for a collection of unrelated facts. Prompt subjects are tagged with demographic traits, enabling measurement of bias across different groups.
```

## Remarks

The source defines a fact as a triple of a subject, a property and an attribute value and roots the attribute sets in Wikidata. Cross-subject prompts ask about other subjects who hold the edited attribute, and cross-property prompts compare the probability of the correct attribute for a second property of the edited subject before and after editing the first. The open-ended descriptions are evaluated by GPT-3.5 and by human annotators.
