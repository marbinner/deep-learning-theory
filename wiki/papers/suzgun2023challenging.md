---
type: paper
title: "Challenging BIG-Bench Tasks and Whether Chain-of-Thought Can Solve Them"
authors: [Mirac Suzgun, Nathan Scales, Nathanael Schärli, Sebastian Gehrmann, Yi Tay, Hyung Won Chung, Aakanksha Chowdhery, Quoc V. Le, Ed H. Chi, Denny Zhou, Jason Wei]
year: 2023
venue: "Findings of the Association for Computational Linguistics: ACL 2023"
arxiv: "2210.09261"
doi: 10.18653/v1/2023.findings-acl.824
summary: "Selects the 23 BIG-Bench tasks on which no prior model matched the average human rater, calls them BIG-Bench Hard, and reports that chain-of-thought prompting lets Codex surpass the average human rater on 17 of them."
review: draft
---

## What it shows

- Curates BIG-Bench Hard (BBH): 23 BIG-Bench tasks (27 subtasks) for which no result reported in the BIG-Bench paper outperformed the average human-rater score (Section 2). The tasks are filtered from 209 BIG-Bench tasks by five criteria: at most three subtasks, at least 103 examples, a human-rater baseline, multiple-choice or exact-match scoring, and a best reported model below the average human rater (Table 1).
- Of the 36 tasks that pass these criteria, 13 are set aside as outside the scope of the work, and the remaining 23 form BBH (Section 2, Appendix D).
- There are 6,511 evaluation examples: 250 for each of the subtasks except Causal Judgement, Penguins in a Table and Snarks, which use all 187, 146 and 178 available test examples (Section 2).
- Evaluates answer-only prompting and chain-of-thought prompting, with three hand-written chain-of-thought exemplars per task and greedy decoding, scoring by exact match of the generated answer against the gold label (Section 3).
- Reports that chain-of-thought prompting raises the unweighted average over the 23 tasks from 56.6 to 73.9 for Codex (code-davinci-002), from 51.8 to 68.4 for InstructGPT (text-davinci-002) and from 52.3 to 65.2 for PaLM 540B (Table 2). With chain of thought Codex surpasses the average human rater on 17 of the 23 tasks, against 5 with answer-only prompting, and PaLM 540B on 10, against 6 (Table 2, Section 4.1).
- Reports that the gain from chain of thought is negative or zero for the smallest models and grows with model scale, and that on some tasks with a flat answer-only scaling curve, chain of thought makes performance improve with scale (Sections 4.2 and 4.3).
- Reports that Codex with chain of thought beats the average human rater by more than 6% but still trails the best human rater by more than 20% (Section 4.1).

## Limits

The benchmark is a fixed selection from BIG-Bench, and a task is in it because no result reported in the BIG-Bench paper beat the average human rater on it (Section 2). The human-rater scores are the ones the BIG-Bench organizers collected, which the paper says are not representative of the whole population (Section 2). The evaluations use three hand-written exemplars per task and greedy decoding, and the paper reports no variation of them. Two of the models evaluated, InstructGPT and Codex, have undisclosed sizes and architectures (Section 3).
