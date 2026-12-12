---
type: paper
title: "Towards AI-Complete Question Answering: A Set of Prerequisite Toy Tasks"
authors: [Jason Weston, Antoine Bordes, Sumit Chopra, Alexander M. Rush, Bart van Merriënboer, Armand Joulin, Tomas Mikolov]
year: 2016
venue: "International Conference on Learning Representations (ICLR 2016)"
arxiv: "1502.05698"
summary: "Introduces the bAbI tasks, twenty synthetic question-answering tasks on simulated stories that each test one reasoning skill, and shows an extended Memory Network solves most but not all of them."
review: draft
---

## What it shows

- A set of twenty synthetic QA tasks built on a unified simulation of a physical world, in which actors move and manipulate objects, so that the text and the question-answer pairs are grounded in a coherent artificial world and the true answers are known from the simulation (Sections 3 and 4).
- Each task is a "leaf" test case that checks one skill — chaining supporting facts, counting, yes/no questions, coreference, time reasoning, deduction, induction, positional and size reasoning, path finding, motivations — and the authors postulate that performing well on all of them is a prerequisite for full text understanding and reasoning (Sections 2 and 6).
- The data generation gives lexical variety through an automated grammar with synonyms for verbs, objects and actors, and the release includes the twenty tasks in English, in Hindi, and with shuffled English words no longer readable by humans (Sections 3 and 4).
- Answers are limited to a single word or a list of words so that evaluation is clear-cut and measured as right or wrong; for each task the paper uses 1000 training and 1000 test questions and counts a task as passed at ≥95% accuracy (Section 3, Section 5).
- Baselines are an N-gram classifier, an LSTM, a Memory Network and a structured SVM that uses external NLP resources; the paper extends the Memory Network with adaptive memories, N-grams and a nonlinear matching function, and the combination AM+NG+NL reaches ≥95% on 16 of the 20 tasks and a mean accuracy of 93, against 75 for the original Memory Network, upgrading 9 tasks from failure to success (Section 5, Table 3).
- Tasks 8 (Lists/Sets) and 7 (Counting) need 5000 and 10000 training examples for ≥95% accuracy, and tasks 17 (Positional Reasoning) and 19 (Path Finding) cannot be solved even with 10000 examples, which the authors take to need a general search algorithm built into the inference procedure (Section 5).
- Training on all twenty tasks jointly rather than one at a time gives generally similar performance for the AM+NG+NL model (Section 5, Table 3).

## Limits

- Even the best model of the paper still fails on several tasks and is trained with strong supervision — the supporting facts are given at training time — which the paper says is a far stronger form of supervision than is typically realistic (Section 5, Section 6).
- In the weakly supervised case with only 1000 training examples or less, no known general, non-hand-engineered method solves the tasks (Section 6).
- The choice of 95% accuracy and 1000 training examples as the bar for a passed task is, in the paper's own footnote, arbitrary (Section 5).
- The simulated language models little of natural language: sentences are short with little nesting and the vocabulary is small, 150 words, with typically 4 actors, 6 locations and 3 objects per task, and the paper says the tasks complement rather than substitute real data (Section 4, Section 6).
- The paper presents the set as not definitive: the simulation allows other task constructions, such as removing lexical variability or rearranging the supporting facts (Section 6).
