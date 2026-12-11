---
type: paper
title: "BoolQ: Exploring the Surprising Difficulty of Natural Yes/No Questions"
authors: [Christopher Clark, Kenton Lee, Ming-Wei Chang, Tom Kwiatkowski, Michael Collins, Kristina Toutanova]
year: 2019
venue: "Proceedings of the 2019 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies, Volume 1 (Long and Short Papers), 2924–2936"
arxiv: "1905.10044"
doi: 10.18653/v1/N19-1300
summary: Introduces BoolQ, a reading comprehension dataset of 16,000 naturally occurring yes/no questions paired with Wikipedia passages, and reports that transfer from entailment data is more effective than paraphrase or extractive QA transfer.
review: draft
---

## What it shows

- Introduces BoolQ, a reading comprehension dataset of 16,000 naturally occurring yes/no questions, each paired with a paragraph from Wikipedia and the title of its article; an example's answer is either "yes" or "no" (Sections 1 and 3).
- Collects the questions from anonymized queries to the Google search engine, identified as yes/no by a set of leading indicator words, keeps those for which a Wikipedia page is among the first five results, and has annotators filter the questions and mark the answer; 3,000 questions with yes/no answers from the Natural Questions training set are added (Section 3.1).
- Splits the questions into 9,400 for training, 3,200 for development and 3,200 for testing, and reports that "yes" answers are slightly more common, at 62.31% of the training set (Section 3.1).
- Categorizes the questions by topic and by type, and the kinds of inference that answering them needs: 38.7% can be answered by paraphrasing, and the others need an example, factual reasoning, another inference, or a subtler inference from what the passage leaves implicit (Tables 1 and 2).
- Trains recurrent, ELMo, OpenAI GPT and BERT models, and reports that pre-training on MultiNLI helps more than pre-training on paraphrase, extractive QA or multiple-choice QA data; its best model, BERTL pre-trained on MultiNLI and then fine-tuned on the BoolQ training set, reaches 80.43% test accuracy, against 62.31% for the majority class and 90% for human annotators (Sections 4 to 5.5, Tables 3 and 4).

## Limits

The baselines are measured on BoolQ alone, with the models the paper chose, and the paper reports no theorem. The dataset is singly annotated, and on 110 randomly chosen examples the annotations reached 90% accuracy against labels that three of the authors agreed on (Section 3.3). The paper writes its total as 16k and its splits as 9.4k, 3.2k and 3.2k; the analysis in Section 3.5 predates an update to the dataset, as the paper notes.
