---
type: paper
title: "Locating and Editing Factual Associations in GPT"
authors: [Kevin Meng, David Bau, Alex Andonian, Yonatan Belinkov]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2202.05262"
summary: Traces the causal effect of hidden states on factual predictions in GPT-2 XL by corrupting the subject token and restoring single states, and finds that middle-layer MLP states at the last subject token mediate factual recall.
review: draft
---

## What it shows

- Introduces **causal tracing**: three runs of a model on a factual prompt, a clean run, a corrupted run in which Gaussian noise is added to the embeddings of the subject tokens, and a corrupted-with-restoration run in which one hidden state is set to its clean value. The indirect effect of a state is the probability of the correct object under the restored run minus that under the corrupted run.
- Finds on 1000 factual statements in GPT-2 XL that the average total effect of corrupting the subject is 18.6%, that a single state at layer 15 of the last subject token has an average indirect effect of 8.7%, and that at that early site the MLP contributions peak at 6.6% while attention reaches 1.6%.
- Finds that the early-site effect is mediated by MLP modules: severing the MLP computations at that token removes the causal effect of the lowest layers, while severing attention does not.
- Tests the localization by editing the weights: a rank-one update to the projection matrix of a middle MLP module inserts a new fact, and the method is evaluated on the zsRE task and on a new dataset of counterfactual assertions.
- Reports that the traces are similar in GPT-J (6B) and GPT-NeoX (20B) and across GPT-2 sizes, with the peak layers differing between models, and that the results are robust to corrupting an additional token after the subject and to other noise distributions, provided the noise is large enough for a substantial total effect.

## Limits

The causal trace localizes a computation but does not show what the computation is: the paper states the mechanism as a hypothesis, that middle-layer MLPs act as key-value memories, and tests it by editing rather than by reading the weights. The method depends on a corruption rule, and the paper notes that the noise must be large enough to create a large total effect for the indirect effects to be measurable. The analysis is of autoregressive transformer language models on factual recall prompts, not of other tasks or architectures.
