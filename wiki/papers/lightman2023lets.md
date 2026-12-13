---
type: paper
title: "Let's Verify Step by Step"
authors:
  - "Hunter Lightman"
  - "Vineet Kosaraju"
  - "Yura Burda"
  - "Harri Edwards"
  - "Bowen Baker"
  - "Teddy Lee"
  - "Jan Leike"
  - "John Schulman"
  - "Ilya Sutskever"
  - "Karl Cobbe"
year: 2023
venue: "arXiv preprint"
arxiv: "2305.20050"
summary: "Trains outcome- and process-supervised reward models for MATH solutions from human step labels; reports 78% solved under best-of-N search with the process-supervised model; releases PRM800K, 800K step-level labels."
review: draft
---

## What it shows

- Introduces the process-supervised reward model (PRM) as trained in this paper: a model that predicts the correctness of each step of a chain-of-thought solution, and whose score for a solution is the product of the correctness probabilities of its steps (Section 2.6, Appendix F).
- Reports that under best-of-N search over samples from a GPT-4 generator, the process-supervised reward model solves 78.2% of the problems of a 500-problem representative subset of the MATH test set, against 72.4% for the outcome-supervised reward model and 69.6% for majority voting, from 1860 solutions generated per problem in total (Section 3, Figure 3, Appendix C).
- In small-scale experiments where the large PRM supervises smaller models on identical datasets, process supervision significantly outperforms both forms of outcome supervision at all data-collection scales (Section 4.1, Figure 4).
- Reports that active learning, surfacing the most convincing wrong-answer solutions to labelers, is about 2.6 times more data efficient than uniform labelling (Section 4.2).
- Releases PRM800K, the dataset of 800,000 step-level human feedback labels over 75K solutions to 12K problems, collected from the large-scale generator (Section 2.4, Appendix B).

## Limits

- The comparison of the large-scale ORM and PRM is not apples-to-apples: their training sets differ in size and construction, as the paper itself notes (Section 2, Section 3).
- The models are fine-tuned from GPT-4 on a 1.5B-token math corpus (MathMix), and the paper cannot rule out subtle contamination of the MATH test set in pretraining (Section 2.2, Section 6.3).
- The generator is not improved by reinforcement learning in this paper; the reward models are evaluated by best-of-N search only (Section 2.1).
- The large-scale experiments are on mathematics (MATH); the paper says it is unknown how broadly the results generalize beyond that domain (Section 6.2).