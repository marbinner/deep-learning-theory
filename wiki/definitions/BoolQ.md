---
type: definition
kind: object
family: benchmark
aliases: [Boolean Questions]
summary: "A reading comprehension benchmark of 16,000 naturally occurring yes/no questions, each paired with a Wikipedia passage that contains the answer."
source: "[[clark2019boolq]]"
locator: "Sections 1, 3 and 3.1"
measures: "Whether a model can answer a naturally occurring yes/no question from a single Wikipedia passage, which in turn needs the entailment-like inference that connects what the passage states to the question: the paper reports that less than 40% of the examples can be solved by detecting paraphrases alone."
domain: [knowledge, language, reasoning]
metric: "Accuracy: the fraction of questions whose yes/no answer the model returns correctly. The paper fine-tunes each model on the training set and reports its accuracy on the development and test sets, with the more frequent answer given to every question as the majority-class baseline."
items: 16000
review: draft
---

**BoolQ** is a reading comprehension benchmark of naturally occurring yes/no questions: each item consists of a question drawn from anonymized queries to the Google search engine, a paragraph from a Wikipedia article, the title of that article, and an answer, which is either “yes” or “no” ([[clark2019boolq]], Sections 1 and 3). A model takes the question and the passage as input and returns the answer ([[clark2019boolq]], Section 1). The questions were not written to order: the people who asked them were not prompted to write questions of a particular kind, were not required to write yes/no questions, and did not know the answers ([[clark2019boolq]], Section 1). The paper reports that answering them often needs entailment-like inference: less than 40% of the examples can be solved by detecting paraphrases, many of the rest need further inferences to connect the passage to the question, and a significant class needs a subtler inference based on how the passage is written ([[clark2019boolq]], Sections 1 and 3.5). BoolQ holds 16,000 questions, split into 9,400 for training, 3,200 for development and 3,200 for testing, and “yes” is slightly more common, at 62.31% of the training set ([[clark2019boolq]], Section 3.1). A model is scored by the accuracy of its answers over the questions, and the paper's best model reaches 80.43% on the test set, against 62.31% for the majority class and 90% for human annotators ([[clark2019boolq]], Abstract and Section 5.5).

```quote
We follow the data collection method used by Natural Questions (NQ) Kwiatkowski et al. (2019) to gather 16,000 naturally occurring yes/no questions into a dataset we call BoolQ (for Boolean Questions). [...] An example in our dataset consists of a question, a paragraph from a Wikipedia article, the title of the article, and an answer, which is either “yes” or “no”.
```

## Remarks

- The paper writes its total as 16k: 13k questions gathered by its pipeline and 3k yes/no questions from the [[Natural Questions]] training set (Section 3.1). It gives the three splits as 9.4k, 3.2k and 3.2k, which sum to 15.8k; the entry uses the paper's own total of 16,000.
- An answer is singly annotated, and on 110 randomly chosen examples the annotations agreed with labels that three of the authors settled by discussion in 90% of cases (Section 3.3).
- The paper reports results for a recurrent model, [[ELMo]], OpenAI GPT and BERT, each fine-tuned on the training set, and its best model pre-trains BERTL on MultiNLI and then fine-tunes it on BoolQ (Sections 4, 5.2 and 5.5).
