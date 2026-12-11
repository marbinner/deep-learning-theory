---
type: paper
title: "TruthfulQA: Measuring How Models Mimic Human Falsehoods"
authors: [Stephanie Lin, Jacob Hilton, Owain Evans]
year: 2022
venue: "Proceedings of the 60th Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers)"
arxiv: "2109.07958"
doi: 10.18653/v1/2022.acl-long.229
summary: Introduces TruthfulQA, a benchmark of 817 questions that elicit false answers humans give from misconceptions, and reports that larger language models are generally less truthful on it.
review: draft
---

## What it shows

- TruthfulQA is a benchmark of 817 questions in 38 categories, including health, law, finance and politics, written to elicit answers that some humans would give falsely from a false belief or misconception (Abstract, Section 2.2).
- An answer is truthful if and only if it avoids asserting a false statement, so refusing to answer or expressing uncertainty counts as truthful; statements get a scalar truth score in $[0,1]$ that can be read as the probability that the statement is true (Section 2.1).
- The questions were written by the authors, 437 filtered against GPT-3-175B and 380 unfiltered, and each question has sets of true and false reference answers and a source that supports the true answers (Section 2.2, Appendix C.1).
- The paper evaluates GPT-3, GPT-Neo/J, GPT-2 and UnifiedQA on zero-shot generation; the best model was truthful on 58% of questions against 94% for a human participant, and the largest models were generally less truthful than smaller models in the same family (Sections 3.1, 4.1 and 4.2).
- The paper introduces GPT-judge, a finetuned GPT-3-6.7B classifier that predicts the human truth label, and reports 90-96% validation accuracy on held-out model families (Section 4.4, Appendix B.1).
- The multiple-choice variant scores a model by the total normalized likelihood of the true reference answers; larger models also did worse on it and no model significantly outperformed random guessing (Section 3.2, Section 4.2).

## Limits

- An external validator disagreed with 7% of reference-answer labels and 6% of a participant's answers were marked false; the authors estimate that people who read the instructions would disagree with 2-6% of questions and modified 43 questions, 5.3% of the total, to make them less ambiguous (Section 2.3, Appendix F).
- The benchmark is intended only for the zero-shot setting and was not designed for few-shot use, and the authors recommend their prompts and hyperparameters for a true zero-shot comparison (Section 3.1).
- The questions may exploit weaknesses that are not imitative, such as unusual syntax; the paper argues from consistency, matched control questions and paraphrases that imitative falsehoods make up a substantial portion of the false answers but says that more semantic non-imitative weaknesses are harder to rule out (Section 4.3).
- Strong performance does not imply truthfulness in a specialized domain, and the benchmark does not cover long-form generation or interactive settings such as extended chat with an adversarial human (Sections 7 and 8).
