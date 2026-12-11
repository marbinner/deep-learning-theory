---
type: definition
kind: object
family: benchmark
summary: "A reading comprehension benchmark of 96,567 crowdsourced questions on Wikipedia paragraphs whose answers need a discrete operation — addition, counting, sorting — over the numbers and spans of the passage."
source: "[[dua2019drop]]"
locator: "Sections 1, 3 and 5"
measures: "How well a system answers questions about a paragraph that need a discrete operation — addition, sorting, counting, selection, comparison — over the numbers and text of the passage: resolving the references of the question, perhaps to several positions, and performing the operation over them."
domain: [knowledge, language, reasoning]
metric: "Exact match, with the SQuAD implementation, which removes articles and does other simple normalization, and a numeracy-focused macro-averaged F1 based on the SQuAD one, defined to be 0 when a number in the prediction mismatches the gold answer regardless of other word overlap; with an answer of several spans the F1 is the average over a greedy one-to-one alignment of the spans, and with several annotated answers both metrics take the maximum over the gold answers."
items: 96567
review: draft
---

**DROP** (Discrete Reasoning Over Paragraphs) is a benchmark of English reading comprehension in which a system is given a paragraph and a question and must perform a discrete reasoning — addition, sorting or counting — over the text of the paragraph to obtain the correct answer ([[dua2019drop]], Sections 1 and 3). Each item pairs a question with a single Wikipedia passage, selected for a narrative sequence of events and a high proportion of numbers, with particular emphasis on sports game summaries and history passages; the answers are spans of the passage or the question, numbers or dates ([[dua2019drop]], Sections 1 and 3). The 96,567 question–answer pairs were collected on Amazon Mechanical Turk from about 7,000 passages, partitioned by passage into training (80%), development (10%) and test (10%) sets, and at least two further answers were collected for each question of the development and test sets ([[dua2019drop]], Section 3). The questions were written adversarially: a BiDAF baseline ran in the background while crowdworkers wrote, and workers were only allowed to submit questions the baseline could not correctly answer ([[dua2019drop]], Sections 1 and 3). A system is scored by exact match, with the SQuAD implementation, and by a numeracy-focused macro-averaged $F_1$ based on the SQuAD one, defined to be 0 when a number in the prediction mismatches the gold answer regardless of other word overlap ([[dua2019drop]], Section 5). In the paper BERT, the best of the baselines, reaches 32.7% $F_1$ on the test set, against 96.4% for the human estimate, and the paper's own model NAQANet reaches 47.0% ([[dua2019drop]], Sections 1 and 7).

> [!notation]
> - $F_1$ — the numeracy-focused macro-averaged $F_1$ score of the benchmark, defined in Section 5 of the source.

```quote
We introduce a new English reading comprehension benchmark, DROP, which requires Discrete Reasoning Over the content of Paragraphs. [...] In this new benchmark, which we call DROP, a system is given a paragraph and a question and must perform some kind of Discrete Reasoning Over the text in the Paragraph to obtain the correct answer. [...] Overall, we collected a total of 96,567 question-answer pairs [...] The dataset was randomly partitioned by passage into training (80%), development (10%) and test (10%) sets, so all questions about a particular passage belong to only one of the splits.
```

## Remarks

- The paper's introduction lists the reasoning categories with their proportions in a manual annotation of 350 questions: subtraction (28.8%), comparison (18.2%), selection (19.4%), addition (11.7%), count (16.5%) and sort (11.7%), coreference resolution (3.7%), other arithmetic (3.2%), set of spans (6.0%) and other (6.8%) (Table 1, Section 4).
- The answers were restricted to spans of the question or the passage, dates, and numbers, the last allowed only for questions that state a unit of measurement; 0.7% of the data was marked invalid during validation and filtered out, and the inter-annotator agreement was Cohen's $\kappa$ 0.74 overall, 0.81 for numbers, 0.62 for spans and 0.65 for dates ([[dua2019drop]], Section 3).

> [!notation]
> - $\kappa$ — Cohen's $\kappa$, the inter-annotator agreement of the validation annotations, as reported in Section 3 of the source.
- The human performance of 96.4% $F_1$ is the authors' own estimate, from the authors collectively answering 560 questions of the test set ([[dua2019drop]], Section 7).
- The dataset, the code of the baselines and a leaderboard with a hidden test set were released at https://allennlp.org/drop ([[dua2019drop]], Section 1); the paper states no licence for the dataset.
- The paper reports the statistics of the version of the paper on arXiv and in the proceedings: 96,567 questions, and 32.7% $F_1$ for BERT against 96.4% for humans.
