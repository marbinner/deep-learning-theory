---
type: definition
kind: object
family: benchmark
summary: "A reading comprehension benchmark of crowdsourced questions on Wikipedia articles whose answers are spans of the passage, scored by exact match and macro-averaged F1."
source: "[[rajpurkar2016squad]]"
locator: "Sections 1, 3 and 6.1"
measures: "How well a system answers natural-language questions about a passage, by selecting the answer span in the passage that the question asks for."
domain: [knowledge, language]
metric: "Exact match (the percentage of predictions that match any one of the ground-truth answers exactly) and macro-averaged F1 (the maximum token-overlap F1 over the ground-truth answers of a question, averaged over questions); both metrics ignore punctuation and articles."
items: 107785
review: draft
---

**SQuAD** (the Stanford Question Answering Dataset) is a benchmark of extractive reading comprehension over Wikipedia: crowdworkers posed questions on paragraphs of English Wikipedia articles, and the answer to each question is a span of text from the corresponding reading passage, with no list of answer choices, so a system must select the answer from all possible spans in the passage. The paper introduces it with 107,785 question–answer pairs on 536 articles, sampled from the top 10,000 English Wikipedia articles by PageRank and partitioned 80/10/10 into training, development and test sets; at least two further answers were collected for every question of the development and test sets. Answers are scored with two metrics that ignore punctuation and articles: exact match, the percentage of predictions that match any one of the ground-truth answers exactly, and macro-averaged F1, the maximum token-overlap F1 over the ground-truth answers of a question, averaged over questions.

```quote
SQuAD contains 107,785 question-answer pairs on 536 articles, and is almost two orders of magnitude larger than previous manually labeled RC datasets such as MCTest (Richardson et al., 2013). [...] SQuAD does not provide a list of answer choices for each question. Rather, systems must select the answer from all possible spans in the passage, thus needing to cope with a fairly large number of candidates.
```

## Remarks

- The counts in the entry are those of SQuAD v1.0, the version the introducing paper reports. The later version SQuAD 2.0 adds over 50,000 unanswerable questions written adversarially by crowdworkers and reports for SQuAD 1.1 87,599 training examples over 442 articles, 10,570 development examples over 48 articles and 9,533 test examples over 46 articles (Table 2).
- The paper measures human performance at 77.0% exact match and 86.8% F1 on the test set, with each question having at least three answers and the second answer treated as the human prediction.
- The SQuAD 2.0 paper states that SQuAD 2.0, as with previous versions of SQuAD, is released under the CC BY-SA 4.0 licence ([[rajpurkar2018know]]); the 2016 paper itself only says the dataset is freely available.
