---
type: paper
title: "MLE-bench: Evaluating Machine Learning Agents on Machine Learning Engineering"
authors: [Jun Shern Chan, Neil Chowdhury, Oliver Jaffe, James Aung, Dane Sherburn, Evan Mays, Giulio Starace, Kevin Liu, Leon Maksin, Tejal Patwardhan, Lilian Weng, Aleksander Mądry]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2025)"
arxiv: "2410.07095"
summary: "Introduces MLE-bench, a benchmark of 75 Kaggle competitions on which AI agents prepare data, train models and submit predictions, scored against the competitions' human leaderboards; the best setup reaches a medal in 16.9% of competitions."
review: draft
---

## What it shows

- MLE-bench is a benchmark of 75 machine learning engineering tasks manually sourced from Kaggle, each a competition with a description, a dataset, locally run grading code and a snapshot of the competition's leaderboard, spanning natural language processing, computer vision and signal processing, with a total prize value of $1,948,016 (Abstract, Sections 1 and 2).
- The headline metric is the percentage of attempts awarded any medal (bronze and above): an agent's submission is graded locally and compared against the competition's Private leaderboard as if the agent had taken part at the time, with the medal thresholds Kaggle uses depending on the number of participating teams (Section 2.2, Table 1). The raw competition score is also reported, but the metrics differ per competition so it does not aggregate (Section 2.2).
- Agents work offline in a Docker container with the dataset, a validation server and no restrictions except that predictions must come from a model rather than the agent's own knowledge and solutions may not be viewed online; runs are capped at 24 hours on a machine with 36 vCPUs, 440GB RAM and a single A10 GPU, and every experiment is repeated with 3 seeds per competition except o1-preview (AIDE) and GPT-4o (AIDE), which use 16 and 36 seeds (Sections 2.3 and 3, Table 2).
- With open-source scaffolds, the best evaluated setup — o1-preview with the AIDE scaffold — achieves at least a Kaggle bronze medal in 16.9% of competitions, about twice the next best model, while GPT-4o with AIDE reaches 8.7%, and the general-purpose scaffolds MLAB and OpenHands reach 0.8% and 4.4% with GPT-4o (Abstract, Section 3.1, Table 2).
- More attempts and more time raise the score in the paper's experiments: pass@8 doubles o1-preview's score to 34.1%, and GPT-4o (AIDE) rises from 8.7% at 24 hours to 11.8% at 100 hours per competition, while extra GPUs barely change GPT-4o's score (Section 1, Sections 3.2 to 3.4, Table 3).
- Agents score well on competitions solvable with well-known approaches but struggle to debug and recover from missteps, and all three scaffolds failed to factor compute and time limits into their strategies (Sections 1 and 3.1).

## Limits

- The tasks select for Kaggle competitions with clear problem statements, clean well-documented datasets and clear metrics; real-world AI R&D may lack a clear problem statement, and the paper says figuring out the dataset and metrics is part of the problem (Section 6).
- Since the competitions are public, models may have memorized answers, solutions or intuitions; the paper's experiments (familiarity, obfuscated descriptions, plagiarism and log analysis) find no systematic inflation of GPT-4o's scores but make no guarantees about future models (Section 4, Section 6).
- MLE-bench uses different train-test splits from the original competitions and re-implements grading, which raises concerns about comparability with the human leaderboards; the authors checked that sample and gold submissions give results consistent with the leaderboard, and note that algorithmic progress may make older competitions easier (Section 6).
- One run of the main setup of 24 hours per competition requires 1800 GPU hours, and o1-preview with AIDE used 127.5M input and 15.0M output tokens on average for one seed of 75 competitions (Section 6).
- The medal rates are for the scaffolds and hyperparameters of the paper, with the authors' modifications to each scaffold; the benchmark itself is agnostic to the method used (Sections 2.3 and A.6).
