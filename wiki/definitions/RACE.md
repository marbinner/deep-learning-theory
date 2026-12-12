---
type: definition
kind: object
family: benchmark
summary: "A reading comprehension benchmark of 27,933 passages and 97,687 four-option multiple-choice questions from English examinations set for Chinese middle- and high-school students."
source: "[[lai2017race]]"
locator: "Abstract and Sections 1, 3.1, 3.2 and 5"
measures: "Whether a system can answer multiple-choice questions about a passage of English prose of the kind set in school examinations, where the questions and the four options were written by human experts and need not be spans of the passage, so that answering a large share of them needs reasoning across one or several sentences rather than matching words."
domain: [knowledge, language, reasoning]
metric: "Accuracy: the proportion of questions for which the option the system chooses is the correct one, over four candidate answers."
items: 97687
review: draft
---

**RACE** is a benchmark of English reading comprehension built from the English examinations set for Chinese students of middle and high school, aged 12 to 18 ([[lai2017race]], Abstract and Section 1). Each item is a passage followed by several [[Multiple-choice question|multiple-choice]] questions, each with four candidate answers of which exactly one is correct; unlike the datasets that preceded it, neither the questions nor the candidate answers are restricted to spans of the passage, so that the options are human-written sentences that need not occur in it ([[lai2017race]], Section 1). It holds 27,933 passages and 97,687 questions, in two subsets with splits of their own: RACE-M, from the middle-school examinations, with 25,421 training, 1,436 development and 1,436 test questions, and RACE-H, from the high-school examinations, with 62,445, 3,451 and 3,498, 5% of each subset being held out for development and 5% for test ([[lai2017race]], Section 3.1 and Table 2). A system is scored by accuracy, the proportion of questions for which the option it chooses is the correct one, over the four options ([[lai2017race]], Section 5). In an annotation of 500 questions, two crowdworkers per question, 59.2% of the questions of RACE were judged to need single-sentence or multi-sentence reasoning and 15.8% to be answerable by word matching; the paper compares this with 21% for CNN/Daily Mail, 20.5% for [[SQuAD]] and 33.9% for NewsQA, figures that Table 4 attributes to Chen et al. (2016) and Trischler et al. (2016) ([[lai2017race]], Section 3.2 and Table 4). In the paper the Gated-Attention Reader reaches 44.1% accuracy and the Stanford Attentive Reader 43.3%, against 73.3% for the crowdworkers and a 94.5% ceiling that the authors set by labelling the proportion of questions that are unambiguous and have a correct answer ([[lai2017race]], Sections 5.1 to 5.3 and Table 5).

```quote
Our new dataset, namely RACE, consists of 27,933 passages and 97,687 questions. [...] each question is provided with four candidate answers – only one of them is correct . [...] both the questions and candidate answers in RACE are not restricted to be the text spans in the original passage; instead, they can be described in any words. [...] We use accuracy as the metric to evaluate different models.
```

## Remarks

- The two subsets differ in size and difficulty: the average passage length is 231.1 in RACE-M and 353.1 in RACE-H (321.9 over the whole dataset), the average question length 9.0 and 10.4 (10.0), the average option length 3.9 and 5.8 (5.3), and the vocabulary size is 32,811 in RACE-M, 125,120 in RACE-H and 136,629 in RACE as a whole (Table 3).
- The paper lists the most frequent subdivisions of the reasoning questions as detail reasoning, whole-picture understanding, passage summarization, attitude analysis and world knowledge, noting that one question may fall into several of them, and states that, to the best of its knowledge, questions like passage summarization and attitude analysis had not been introduced by any of the existing large-scale machine comprehension datasets (Section 3.3).
- The raw data came from three free public websites in China and held 137,918 passages and 519,878 questions; the paper removed items whose format differs from four options, items that are not self-contained because they contain images, tables or the keywords "underlined" or "paragraph", and duplicated articles, and it read the answers that one site stores as images with two optical character recognition programs, keeping only the answers on which the two agree (Section 4).
- The paper says that, because the articles and questions were written to test Chinese students learning English as a foreign language, their vocabulary and language constructs are simpler than those of news and Wikipedia articles in other question-answering datasets (Section 3.1).
- The dataset is freely available at http://www.cs.cmu.edu/~glai1/data/race/ and the code of the baselines at https://github.com/qizhex/RACE_AR_baselines (Abstract).
- The proportions of reasoning types come from an annotation of 500 questions sampled from RACE-M and RACE-H, 50 passages from each with five questions each, not from the whole dataset (Section 3.2).
