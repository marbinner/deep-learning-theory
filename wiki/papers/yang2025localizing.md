---
type: paper
title: "Localizing Task Recognition and Task Learning in In-Context Learning via Attention Head Analysis"
authors: [Haolin Yang, Hakaze Cho, Naoya Inoue]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2509.24164"
summary: Identifies attention heads for task recognition and task learning in pretrained language models, and shows by ablation and input perturbation that the two components are separately controllable.
review: draft
---

## What it shows

- Proposes Task Subspace Logit Attribution, scores each attention head by its projection onto the subspace of label unembeddings for task recognition and by its alignment with correct-minus-incorrect label directions within that subspace for task learning, and ranks heads by these scores (Section 3.2, Eq. (2) and Eq. (3)).
- Evaluates on seven classification datasets with 8-shot demonstrations across six open-weight models (Llama3-8B, Llama3.1-8B, Llama3.2-3B, Qwen2-7B, Qwen2.5-32B, Yi-34B), reporting the numbers for Llama3-8B unless stated otherwise, and shows that top task-recognition heads overlap strongly with induction heads while task-learning heads overlap with induction heads far less, and that task-recognition heads attend more to demonstration labels while task-learning heads attend more to the query (Section 4.1, Figures 2 to 6).
- Reports that ablating the top 3% of task-recognition heads collapses the fraction of predictions within the demonstration label set from nearly 100% to about 20% and sharply lowers accuracy, while ablating the top 3% of task-learning heads lowers accuracy by about 30% with only about a 10% drop in that fraction (Section 4.2, Figure 7).
- Reports that shuffling the characters of demonstration texts makes task-learning ablation have little effect while task-recognition ablation remains harmful, and replacing demonstration labels with arbitrary tokens makes task-recognition ablation have little effect while task-learning ablation behaves as before (Section 4.2, Figure 8).

## Limits

- The experiments are on classification tasks with 8-shot demonstrations and on selected open-weight models, with an LLM-generated review generation task added for steering experiments (Sections 4.2 and 4.3).
- The head scores are computed from the first 50 queries of each dataset and summed over prompts; the paper reports robustness checks in the appendices (Section 3.2).
- The paper gives a theoretical guarantee for the task-recognition score (Theorem 1) but none for the task-learning score, which it defines as the alignment of the projected head output with the average correct-minus-incorrect label direction inside the task subspace (Section 3.2).
