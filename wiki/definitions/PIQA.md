---
type: definition
kind: object
family: benchmark
summary: "A benchmark of two-way multiple-choice questions about physical commonsense, in which a model chooses the more appropriate of two solutions to an everyday physical goal."
source: "[[bisk2020piqa]]"
locator: "Dataset"
measures: "The ability of a language model to link text to an intuitive-physics model of the world, tested by asking which of two similar solutions is the more appropriate one for a physical goal."
domain: [reasoning, knowledge]
metric: "Accuracy over the two-way choice: a question counts as correct when the model chooses the correct solution, and the score is the fraction of questions answered correctly."
review: draft
---

**PIQA**, Physical Interaction: Question Answering, is a benchmark of physical commonsense whose questions are two-way [[multiple-choice question]]s: each gives a goal, such as how to make an outdoor pillow, and two candidate solutions, and a model or a human must choose the most appropriate solution, of which exactly one is correct; in some questions both solutions are technically correct but one is more convenient and preferable. The questions were written from prompts derived from instructables.com, with the wrong solution supplied by the annotator as a permutation of the right one that makes it invalid, often subtly, and the data was then filtered with the AFLite algorithm to remove annotation artifacts. A score is the accuracy over the questions: the fraction on which the model chooses the correct solution.

```quote
We introduce a new dataset, PIQA , for benchmarking progress in physical commonsense understanding. The underlying task is multiple choice question answering: given a question $\boldsymbol{q}$ and two possible solutions $\boldsymbol{s_{1}},\boldsymbol{s_{2}}$, a model or a human must choose the most appropriate solution, of which exactly one is correct.
```

## Remarks

- The source states the size of the data only approximately: "over 16,000" training questions, with about 2,000 held out for development and about 3,000 for testing (the subsection "Statistics"). The entry therefore leaves `items` empty, since no exact count is stated.
- The source reports human accuracy of 94.9% on the development set, against 77.1% for its best model, RoBERTa-Large, on the test set, 69.2% for GPT and 66.8% for BERT-Large, with random chance at 50.0% (Table 1).
- The goals average 7.8 words and both the correct and the incorrect solutions average 21.3 words, as tokenized by spaCy (the subsection "Statistics").
