---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 70,000 four-way commonsense completion questions, built by adversarial filtering from ActivityNet video captions and WikiHow articles, on which humans score 95.6% and the best model of the paper 47.3%."
source: "[[zellers2019hellaswag]]"
locator: "Abstract, Sections 1 and 4, and Table 1"
measures: "Whether a model can choose the true continuation of a described event from machine-generated alternatives that a strong discriminator could not tell apart; the paper presents it as a test of physically situated commonsense reasoning."
domain: [language, reasoning]
metric: "Four-way multiple-choice accuracy: the model returns a logit for each context and ending pair and is trained with a four-way cross-entropy loss to predict the correct ending, and the score is the accuracy over the four choices. The human baseline is the majority vote of five crowd workers."
items: 70000
review: draft
---

**HellaSwag** is a benchmark for commonsense natural language inference. Each question gives a context, a description of an event taken from an ActivityNet video caption or a WikiHow how-to paragraph, and four endings, exactly one of which is the true continuation; the other three are machine-generated wrong endings that adversarial filtering selected because a strong discriminator could not tell them from the true one. The benchmark holds 70,000 questions, built from the 25,000 best ActivityNet contexts and the 45,000 best WikiHow contexts kept after human validation. Its validation and test splits have 10,000 examples each, and each split is divided into 5,000 in-domain examples, from categories seen in training, and 5,000 zero-shot examples, from held-out categories. A model returns a logit for each context and ending pair and is trained with a four-way cross-entropy loss, and its accuracy is measured over the four choices. Humans reach 95.6% on the test split, and the best model in the paper, BERT-Large, reaches 47.3%.

```quote
We study this question by introducing HellaSwag, [...] a new benchmark for commonsense NLI. We use Adversarial Filtering (AF), a data-collection paradigm in which a series of discriminators is used to select a challenging set of generated wrong answers. [...] the resulting dataset of 70k problems is easy for humans (95.6% accuracy), yet challenging for machines (${<}50\%)$.
```

## Remarks

- The name stands for Harder Endings, Longer contexts, and Low-shot Activities for Situations With Adversarial Generations (Section 1).
- The wrong endings come from OpenAI GPT finetuned on the source domain, and Adversarial Filtering replaces the ones that BERT-Large classifies easily, in rounds that re-partition the data into a dummy training and a dummy test split (Section 2, Appendix A). During human validation, crowd workers are given a context and six endings, one true and five from adversarial filtering, and the endings they judge realistic are replaced (Section 4.3, Appendix E).
- The paper keeps the 25,000 best ActivityNet and 45,000 best WikiHow contexts, where best means the highest probability that workers choose the true ending over the three easiest negatives as judged by a naive Bayes model (Appendix E). The ActivityNet and WikiHow parts of the validation and test splits have 3.2K and 3.5K, and 6.8K and 6.5K examples respectively (Table 1).
- The paper also calls the benchmark a dataset for physically situated commonsense reasoning and argues that benchmarks of this kind must co-evolve with the state of the art rather than stay fixed (Sections 6.3 and 7).
