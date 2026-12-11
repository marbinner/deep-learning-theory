---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 43,972 crowdsourced fill-in-the-blank pronoun resolution problems, of which the 12,282 that AfLite keeps form the debiased dataset the baselines are evaluated on; a model chooses between two mentions."
source: "[[sakaguchi2020winogrande]]"
locator: "Abstract, Sections 3, 3.1 and 4.2, and Tables 3 and 5"
measures: "Whether a model resolves a pronoun by commonsense rather than by word association or other dataset-specific bias, on problems written and filtered to reduce those shortcuts."
domain: [language, reasoning]
metric: "Accuracy: the fraction of problems for which the model chooses the correct one of the two answer options that can fill the blank."
items: 43972
review: draft
---

**WinoGrande** is a benchmark of commonsense pronoun resolution in the style of the Winograd Schema Challenge. A problem is a sentence with a blank where the mention of one of two entities stands, and the model chooses which of the two answer options fills it, so that the problems are meant to be easy for people and hard for models that rely on statistical patterns rather than on what the situation means. The problems were written by crowd workers as twin sentences, pairs that differ by a trigger word that flips the correct answer, and were then filtered by the AfLite algorithm, which removes the problems whose correct answer an ensemble of linear classifiers can predict from a RoBERTa embedding. The debiased dataset has 12,282 problems: 9,248 for training, 1,267 for development and 1,767 for test. The problems that AfLite filtered out are released as additional training data, so that the full release has 43,972 problems: 40,938 for training, 1,267 for development and 1,767 for test. A model is scored by its accuracy, the fraction of problems on which it chooses the correct option. On the debiased test set the best baseline, RoBERTa, reaches 79.1% and the majority vote of three crowd workers 94.0%.

```quote
To investigate this question, we introduce WinoGrande, a large-scale dataset of 44k problems, inspired by the original WSC design, but adjusted to improve both the scale and the hardness of the dataset. The key steps of the dataset construction consist of (1) a carefully designed crowdsourcing procedure, followed by (2) systematic bias reduction using a novel AfLite algorithm that generalizes human-detectable word associations to machine-detectable embedding associations.
```

## Remarks

- WinoGrande departs from the original Winograd Schema Challenge in three ways that the paper names: it is a fill-in-the-blank problem where the original writes an explicit pronoun, its problems are written by crowd workers rather than by a few linguistics experts, and about a third of the problems in the debiased set are not twins, because AfLite can remove one of a pair (Section 3.1).
- The paper calls the whole release WinoGrande_all, which holds 43,972 problems; the 12,282 problems that AfLite keeps are the debiased dataset on which the baselines are evaluated (Section 3, Table 5).
- The paper reports the human figure as the majority vote of three crowd workers per problem (Section 4.1, Table 3).
- The problems were collected on Amazon Mechanical Turk, with twin sentences of 15 to 30 words and at least 70% word overlap within a pair; 77k questions were collected and 68% of them, 53k, passed validation (Section 2).
