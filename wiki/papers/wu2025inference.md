---
type: paper
title: "Inference Scaling Laws: An Empirical Analysis of Compute-Optimal Inference for Problem-Solving with Language Models"
authors: [Yangzhen Wu, Zhiqing Sun, Shanda Li, Sean Welleck, Yiming Yang]
year: 2024
venue: "The Thirteenth International Conference on Learning Representations (ICLR 2025), Poster; the arXiv version cited here is the 2024 preprint, titled as above; the published title is \"Inference Scaling Laws: An Empirical Analysis of Compute-Optimal Inference for LLM Problem-Solving\""
arxiv: "2408.00724"
summary: "Compares model sizes and inference strategies under a fixed inference-compute budget on mathematics problems, proves that voting saturates, and proposes a tree search that is Pareto-optimal in the experiments."
review: draft
---

## What it shows

- Given a fixed number of inference FLOPs per problem, the error rate of a model falls and then saturates as more samples are drawn, and the model size that is optimal at that budget varies with the budget (Section 4.2, Figure 1).
- Under an inference budget, a smaller model with more samples can match a larger model with fewer: Llemma-7B needs about half the FLOPs of Llemma-34B for comparable accuracy on MATH and GSM8K, with sampling, MCTS or the paper's tree search (Section 4.2).
- The accuracy of majority voting and of weighted majority voting converges almost surely as the number of samples grows, to a limit fixed by the model's distribution over answers and, for the weighted version, by the reward model (Theorems 1 and 2, Section 3.1).
- A regression on the compute-optimal model size gives a power law with an exponent of 1.19: the inference budget grows as the model size to that power, times a constant (Section 4.2).
- The paper's tree search, Rebase, is the best cost-performance strategy in its experiments, reaching higher accuracy than sampling with weighted voting at 7 times less compute with the 7B model (Section 4.3, Table 1).

## Limits

- The experiments are on MATH500 and GSM8K with Pythia and Llemma models fine-tuned on MetaMath — the Pythia models on its GSM8K part — and Mistral-7B, with one Llemma-34B reward model that was fine-tuned on Math-Shepherd (Section 4.1, Appendix C).
- The theorems are about voting with a fixed model: they say that the accuracy has a limit, not what the limit is for a trained model, and they do not cover tree search (Section 3.1, Remarks).
- The paper's comparison of model sizes holds the training data fixed and uses an approximation of inference FLOPs (Section 4.2).
