---
type: definition
kind: object
summary: "ConflictEdit is a dataset of pairs of logically connected edits, Reverse Edit and Composite Edit, for measuring knowledge conflict after editing."
axis: [data, target]
source: "[[li2024unveiling]]"
locator: "Section 2.2.1 and Section 2.2.2"
review: draft
---

**ConflictEdit** is a dataset built from Wikidata for measuring knowledge conflict between consecutive edits. It has two kinds of instance. A **Reverse Edit** is a pair of edits on reverse relations, sharing the same subject and relation after reversal, such as a change to a husband followed by a change to a wife. A **Composite Edit** is a pair of edits linked by a logical rule through a tied fact that neither edit targets, such as a work's language and its author's language with the fact that the work is the author's notable work as the tied fact. Each pair has its own conflict metrics, and the Composite Edit instances use a tied fact that GPT-2 XL and GPT-J both answer correctly before editing.

```quote
We construct our ConflictEdit dataset from WikiData (Vrandecic & Krötzsch, 2014), which consist of two types of edits, namely Reverse Edit and Composite Edit, as defined in Equation 2 and Equation 4.
To begin with, we follow Ho et al. (2020) to obtain several reverse and composite logical rules in WikiData.
We construct ConflictEdit by sampling thousands of data of Reverse Edit and Composite Edit edits respectively.
In the Composite Edit setup, we respectively utilize GPT2-XL (1.5B) (Radford et al., 2019) and GPT-J (6B) (Wang & Komatsuzaki, 2021) to confirm the correctness of the tied fact $k_{f}$ before experiments.
Also, we use GPT-4 (OpenAI, 2023) to generate neighbor prompts for every relation (Dataset construction details are in Appendix A.1.1).
```

## Remarks

The dataset and its metrics are defined in the source's Section 2.2. The Conflict Score compares the probability of the new fact with that of the old fact, and Conflict Magnitude measures the fall in the probability of the old fact relative to the intermediate model; a Tied Fact Damage measures the fall in the probability of the tied fact in a Composite Edit. The source also introduces a separate RoundEdit dataset for knowledge distortion of multi-valued relations, which is not this dataset.
