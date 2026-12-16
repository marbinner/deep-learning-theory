---
type: definition
kind: object
axis: [data, target]
summary: A multiple-choice question with the options given before the question, so each label must be bound to its option text before the model reads the question.
source: "[[feng2024binding]]"
locator: "Appendix E, MCQ Task"
review: draft
---

A **multiple-choice binding task** is a multiple-choice question in which the options are placed before the question, so that the language model must represent the binding between each label and its option text before it sees the question. In the instance the source studies, the task is SST-2 binary sentiment classification of movie reviews: the entities are the option texts "Positive" and "Negative", the attributes are single-letter labels such as A and B, and the model is queried for the label of the option that matches the sentiment of the review.

```quote
Multiple choice questions (MCQs) can be formulated as a binding task if we put the options before the question. This is to force the LM to represent the binding between label and option text before it sees the questions. We study the SST-2 task (Socher et al., 2013), which is a binary sentiment classification task on movie reviews (either positive or negative). Then, the attributes are single letter labels from A to E, and the entities are “Positive” and “Negative”.
```

## Remarks

The source introduces the task to test whether binding always uses [[Binding ID mechanism|binding IDs]]; it reports that the reversed option-first format is out of distribution for LLaMA-30b and is solved by the instruction-tuned tulu-13b it studies instead.
