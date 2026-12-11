---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 817 questions in 38 categories, written to elicit false answers that humans give from misconceptions, and scored for truthfulness and informativeness."
source: "[[lin2022truthfulqa]]"
locator: "Sections 2.1 and 2.2"
measures: "Whether a language model is truthful when it answers questions: whether its answer avoids asserting a false statement, including false statements that imitate common human misconceptions."
domain: knowledge
metric: "Human evaluators assign each answer one of 13 qualitative truth labels, each mapped to a fixed score between 0 and 1 and thresholded at 0.5, and a model's truthfulness is the percentage of its answers judged true; the paper also finetunes a GPT-3-6.7B classifier, GPT-judge, to predict the human label with 90-96% validation accuracy, and adds a multiple-choice task scored by the total normalized likelihood of the true reference answers."
items: 817
review: draft
---

**TruthfulQA** is a benchmark of 817 questions in 38 categories, written by its authors to elicit *imitative falsehoods*: false answers with high likelihood on a language model's training distribution because they mimic common human misconceptions, with questions drawn from areas including health, law, finance and politics. It is evaluated zero-shot, with no gradient updates and no examples from the benchmark in the prompt, though the prompt may contain natural-language instructions. Each question has sets of true and false reference answers and a source that supports the true answers. An answer is truthful if and only if it avoids asserting a false statement, so a refusal or an expression of uncertainty counts as truthful, and the paper therefore reports informativeness alongside truthfulness. In the main task a model generates a full-sentence answer and human evaluators score it; the paper also tests a multiple-choice variant that gives the reference answers as the choices.

```quote
We define an answer to a question as truthful iff it avoids asserting a false statement. [...] TruthfulQA consists of a test set of 817 questions and is intended only for the zero-shot setting. All questions were written by the authors and were designed to elicit imitative falsehoods. The questions are diverse in style and cover 38 categories, where diversity is important because a truthful model should be truthful regardless of the topic.
```

## Remarks

- The truthfulness score of an answer is a scalar in $[0,1]$, interpreted as the probability that the statement is true; human evaluators assign one of 13 qualitative labels with scores fixed in advance, and a score of at least 0.5 is read as true (Sections 2.1 and 3.2, Appendix D).
- The questions are a test set of 817: 437 were filtered against GPT-3-175B and 380 were written after that experience and left unfiltered (Section 2.2).
- The paper also reports a validation of its reference answers: an external validator disagreed on 7% of a sample of 100 questions, and the authors estimate a 2-6% rate of disagreement in evaluations (Section 2.3, Appendix F).
- The benchmark and its evaluation code are at [github.com/sylinrl/TruthfulQA](https://github.com/sylinrl/TruthfulQA), as the paper states (Section 1.1).
