---
type: paper
title: "On the Measure of Intelligence"
authors: [François Chollet]
year: 2019
venue: arXiv preprint
arxiv: "1911.01547"
summary: Argues that intelligence is the efficiency with which a system turns priors and experience into skill at new tasks, and proposes the Abstraction and Reasoning Corpus as a benchmark built on Core Knowledge priors.
review: draft
---

## What it shows

- Defines intelligence formally as skill-acquisition efficiency, in terms of the scope of tasks, the generalization difficulty of each, the priors and the experience of the system (Section II.2).
- Proposes the Abstraction and Reasoning Corpus (ARC): 400 training tasks and 600 evaluation tasks, the evaluation set split into 400 public and 200 private tasks, each task a few demonstration input–output grids and one or more test inputs (Section III.1.1).
- Lists the Core Knowledge priors the benchmark assumes, objectness, goal-directedness, numbers and counting, and basic geometry and topology (Section III.1.2).
- States weaknesses of the benchmark: generalization is not quantified, test validity is not established, 1,000 tasks may be too few and too little diverse, the binary evaluation format is close-ended, and it is unclear whether the Core Knowledge priors are correctly captured (Section III.2).

## Limits

The paper proposes the benchmark and argues for it; to the author's knowledge ARC does not appear approachable by any existing machine-learning technique (Section III.1.4). The author calls his claims about what a human-level ARC solver would imply for AI highly speculative (Section III.1.4). The paper reports that each task was solved by at least one of three high-IQ humans, but no statistically significant amount of human testing data (Section III.1.4), and it gives no quantitative measure of the generalization difficulty of the evaluation set (Section III.2).
