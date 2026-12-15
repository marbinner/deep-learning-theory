---
type: paper
title: "Measuring and Narrowing the Compositionality Gap in Language Models"
authors: [Ofir Press, Muru Zhang, Sewon Min, Ludwig Schmidt, Noah A. Smith, Mike Lewis]
year: 2023
venue: "Findings of the Association for Computational Linguistics: EMNLP 2023, pages 5687-5711"
arxiv: "2210.03350"
doi: 10.18653/v1/2023.findings-emnlp.378
summary: Introduces the compositionality gap, the fraction of compositional questions answered wrong although both sub-questions are answered right, and shows it stays near 40 per cent across GPT-3 sizes while elicitive prompts narrow it.
review: draft
---

## What it shows

- Introduces the term **compositionality gap** for the fraction of compositional questions that a model answers incorrectly out of all the compositional questions for which it answers the sub-questions correctly (Section 1).
- Builds Compositional Celebrities (CC), 8.6k automatically generated 2-hop questions that combine facts each of which has likely appeared many times in training with another fact in a combination unlikely to have appeared in training, and measures the gap on the GPT-3 family with 2-shot prompts: the gap stays at a roughly constant 40% between model sizes and between the InstructGPT and non-Instruct families, while single-hop and multi-hop accuracy both improve with scale (Section 2, Figure 1). On the hardest category, Birth Year/Literature Nobel Prize Winner, davinci-002 answers 1.2% of the 2-hop questions correctly but 80% of the sub-questions (Section 2).
- Reports that confidence about the sub-answers predicts composition: as the perplexity assigned to the correct sub-question answers decreases, the probability of answering the compositional question correctly increases, from 42.6% in the 1.232-6.738 perplexity bin to 81.1% in the 1.000-1.002 bin of the worse-perplexity sub-answer (Section 2, Appendix Figure 5).
- Introduces **self-ask**, a prompt in which the model explicitly states and answers follow-up sub-questions before the final answer, and reports that elicitive prompts narrow the gap: on CC, self-ask reaches 79.6% with InstructGPT-Davinci-002 and 54.2% with Davinci, where "Let's think step by step" reaches 45.7% and 1.1% (Section 3); on the hand-written 2-hop dataset Bamboogle, accuracy with davinci-002 rises from 17.6% with direct prompting to 46.4% with chain of thought, 57.6% with self-ask and 60.0% with self-ask plus a search engine (Table 1).
- Shows that the structure of self-ask lets a search engine answer the follow-up questions in place of the model, which further improves accuracy on all datasets, sometimes by as much as 10% absolute (Sections 3.3 and 3.6).

## Limits

The gap measurement covers models of 1 billion to 175 billion parameters only; the paper says the behaviour of larger models could differ (Section 6). The experiments are 2-hop question answering in English; the paper's manual experiments on semantic parsing, arithmetic and logic puzzles are described as limited (Section 6). The claim that elicitive prompts narrow the gap is shown on CC only, since the paper lacks sub-questions for the other datasets (Section 3). Whether a model composes facts it saw separately in pretraining or recalls a pair seen together is not controlled for in any dataset; CC and Bamboogle are designed so the compositional question itself was unlikely to appear in training, which does not address co-occurrence of the component facts.
