---
type: paper
title: "TIES-Merging: Resolving Interference When Merging Models"
authors: [Prateek Yadav, Derek Tam, Leshem Choshen, Colin Raffel, Mohit Bansal]
year: 2023
venue: "Neural Information Processing Systems (NeurIPS 2023)"
arxiv: "2306.01708"
review: draft
summary: Attributes the drop of merged models to redundant parameter values and to sign disagreement between task vectors, and merges by trimming, electing signs and disjoint averaging.
---

## What it shows

> [!notation]
> - $\tau$ — a task vector: the difference between the fine-tuned weights and the pre-trained weights.
> - $\gamma$ — the sign vector of a task vector: the entry-wise signs of its values.

- Identifies two sources of **interference** when task vectors are added: redundant parameter values, which one task changes little and others change a lot, and sign disagreement, where different tasks move the same parameter in opposite directions; both shrink the values of the merged model (Section 1).
- Introduces **TIES-Merging**, three steps on the task vectors: trim each vector to its top $k\%$ values by magnitude and reset the rest to zero; elect, for each parameter, the sign with the largest total magnitude across the models; and average only the values whose sign agrees with the elected one (Section 4, Algorithm 1). The merged model is $\theta_{\mathrm{init}} + \lambda \tau_m$.
- Reports that keeping the top 20% of a task vector's values does not degrade its task's performance (Section 3), and that sign conflicts occur already between two models and grow with the number of models merged (Section 3, Figure 4).
- Reports that TIES-Merging beats task arithmetic, simple averaging, Fisher merging and RegMean across eleven (IA)3 tasks on T0-3B, seven T5 tasks and eight CLIP ViT tasks, by 2.5% with a validation set on the (IA)3 tasks and 1.8% and 1.5% on the ViT tasks, and by more as the number of merged tasks grows (Section 6, Table 1, Figure 6). With an oracle sign vector taken from a multitask model, the merged model reaches 72.0% against 73.1% for the multitask model (Section 7.4).
- Reports that flipping the signs of the top 20% of a task vector's values collapses performance, while flipping the bottom 80% hardly changes it (Section 7.2), and that interference exists even between checkpoints of the same task (Section 6).

## Limits

The method has hyperparameters — the trim fraction and the scaling $\lambda$ — that the experiments set on validation sets; a fixed recipe with top-20% trimming and $\lambda = 1$ is given for settings without one (Section 5). The claim that interference explains the merged model's drop is supported by measurements of parameter values, not proved. The paper's experiments cover T5, ViT and (IA)3 models on the listed benchmarks; no result is proved.
