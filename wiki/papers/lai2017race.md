---
type: paper
title: "RACE: Large-scale ReAding Comprehension Dataset From Examinations"
authors: [Guokun Lai, Qizhe Xie, Hanxiao Liu, Yiming Yang, Eduard Hovy]
year: 2017
venue: "Proceedings of the 2017 Conference on Empirical Methods in Natural Language Processing, 785–794"
arxiv: "1704.04683"
doi: 10.18653/v1/D17-1082
aliases: ["Lai et al. 2017"]
summary: "Introduces RACE, a reading comprehension benchmark of 27,933 passages and 97,687 four-option multiple-choice questions from English examinations set for Chinese middle- and high-school students."
review: draft
---

## What it shows

- Introduces RACE, a dataset for benchmark evaluation of reading comprehension, collected from the English examinations set for Chinese students of middle and high school aged 12 to 18; it consists of 27,933 passages and 97,687 questions, and the questions and their candidate answers were written by human experts, English instructors, rather than crowd-sourced or generated (Abstract, Sections 1 and 4).
- Each item is a passage followed by several questions, each with four candidate answers of which exactly one is correct; unlike the datasets before it, neither the questions nor the candidate answers are restricted to spans of the passage, so an option is a human-written sentence that need not occur in it (Section 1, Table 1).
- The dataset is divided into RACE-M, from the middle-school examinations, and RACE-H, from the high-school examinations, with 5% of each held out for development and 5% for test: RACE-M has 6,409 training, 368 development and 362 test passages and 25,421, 1,436 and 1,436 questions, RACE-H has 18,728, 1,021 and 1,045 passages and 62,445, 3,451 and 3,498 questions, and RACE totals 25,137, 1,389 and 1,407 passages and 87,866, 4,887 and 4,934 questions (Section 3.1, Table 2).
- The passages average 231.1 in length in RACE-M and 353.1 in RACE-H (321.9 over RACE), the questions 9.0 and 10.4 (10.0), the options 3.9 and 5.8 (5.3), and the vocabulary size of the whole dataset is 136,629 (Table 3).
- In an annotation of 500 questions by Amazon Mechanical Turk workers, two per question, 59.2% of the questions of RACE need single-sentence or multi-sentence reasoning and 15.8% are answerable by word matching; the paper compares this with 21% for CNN/Daily Mail, 20.5% for SQuAD and 33.9% for NewsQA, figures that Table 4 attributes to Chen et al. (2016) and Trischler et al. (2016) (Section 3.2, Table 4).
- The paper lists the most frequent subdivisions of the reasoning questions as detail reasoning, whole-picture understanding, passage summarization, attitude analysis and world knowledge, one question being allowed to fall into several, and states that, to the best of its knowledge, questions like passage summarization and attitude analysis had not been introduced by any existing large-scale machine comprehension dataset (Section 3.3).
- Systems are scored by accuracy, the proportion of questions for which the chosen option is correct; on the full dataset the Gated-Attention Reader reaches 44.1% and the Stanford Attentive Reader 43.3%, against 73.3% for the Turkers and a 94.5% ceiling that the authors obtain by labelling the proportion of questions that are unambiguous and have a correct answer (Sections 5.1 to 5.3, Table 5).
- The raw data came from three free public websites in China and held 137,918 passages and 519,878 questions; after removing items whose format differs from four options, items that are not self-contained (those containing images, tables, "underlined" or "paragraph"), and duplicated articles, and after optical character recognition of the answers stored as images on one site, 27,933 passages and 97,687 questions remain (Section 4).

## Limits

- The paper is a dataset paper with baseline experiments from 2017 (a sliding-window matcher, the Stanford Attentive Reader and the Gated-Attention Reader); it does not report results of pretrained language models.
- The passages and questions were designed to test Chinese students learning English as a foreign language, and the paper says their vocabulary and language constructs are simpler than those of news and Wikipedia articles in other question-answering datasets (Section 3.1).
- The proportions of reasoning types come from an annotation of 500 questions sampled from RACE-M and RACE-H, not from the whole dataset (Section 3.2).
- The paper says the raw data was checked not to include example questions of examinations with copyright, such as SSAT, SAT, TOEFL and GRE (Section 4, footnote 2).
