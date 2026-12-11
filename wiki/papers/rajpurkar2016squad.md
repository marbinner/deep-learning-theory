---
type: paper
title: "SQuAD: 100,000+ Questions for Machine Comprehension of Text"
authors: [Pranav Rajpurkar, Jian Zhang, Konstantin Lopyrev, Percy Liang]
year: 2016
venue: "Proceedings of the 2016 Conference on Empirical Methods in Natural Language Processing (EMNLP), 2383–2392"
arxiv: "1606.05250"
doi: 10.18653/v1/D16-1264
summary: Introduces SQuAD, a crowdsourced reading comprehension dataset of over 100,000 questions on Wikipedia articles whose answers are spans of the passage, scored by exact match and macro-averaged F1.
review: draft
---

## What it shows

- Introduces the Stanford Question Answering Dataset (SQuAD), a crowdsourced reading comprehension dataset of 107,785 question–answer pairs on 536 Wikipedia articles, where the answer to every question is a span of text from the corresponding reading passage and no list of answer choices is given (Sections 1 and 3).
- The 536 articles were sampled uniformly at random from the top 10,000 English Wikipedia articles by PageRank; paragraphs shorter than 500 characters were removed, giving 23,215 paragraphs; the articles were partitioned randomly 80/10/10 into training, development and test sets (Section 3).
- Crowdworkers were tasked with asking and answering up to five questions per paragraph, were encouraged to enter questions in their own words, and had to highlight answers in the passage; at least two further answers were collected for each question of the development and test sets (Section 3).
- The best logistic regression model reaches 51.0% F1 on the development and test sets against a sliding-window baseline of about 20% and a human F1 of 86.8%; the model selects the sentence containing the answer with 79.3% accuracy (Sections 6.2, 6.3 and 7).
- The metrics ignore punctuation and articles: exact match is the percentage of predictions matching any ground-truth answer exactly, and F1 is the maximum token-overlap F1 over the ground-truth answers of a question, averaged over questions (Section 6.1).

## Limits

The paper is a dataset and empirical paper: it describes the dataset, builds a logistic regression model on it and evaluates it against sliding-window baselines; those models are those of 2016. The dataset counts in the paper are those of v1.0; the follow-up SQuAD 2.0 adds unanswerable questions and reports different statistics for SQuAD 1.1. Human performance is measured by treating the second answer to each question as the human prediction and keeping the other answers as ground truth; the paper attributes mismatches mostly to inclusion/exclusion of non-essential phrases rather than to fundamental disagreements about the answer.
