---
type: paper
title: "Learning to (Learn at Test Time): RNNs with Expressive Hidden States"
authors: [Yu Sun, Xinhao Li, Karan Dalal, Jiarui Xu, Arjun Vikram, Genghan Zhang, Yann Dubois, Xinlei Chen, Xiaolong Wang, Sanmi Koyejo, Tatsunori Hashimoto, Carlos Guestrin]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267:57503-57522"
arxiv: "2407.04620"
summary: "The paper that introduces the test-time training (TTT) layer: a sequence modeling layer whose hidden state is a model trained by a step of self-supervised learning on each token, with linear complexity and a state of fixed size."
review: draft
---

A sequence modeling layer is presented as a hidden state, an update rule and an output rule. The key idea of the paper is to make the hidden state a machine learning model itself and the update rule a step of self-supervised learning on the current token, so that the state is updated by training even on test sequences; the layers are called Test-Time Training (TTT) layers. The layer has the same interface as an RNN layer or self-attention, trains end to end with the network around it (an outer loop over the rest of the network, an inner loop over the state's weights), and takes time linear in the length of the sequence with a state of fixed size. Two instantiations are proposed: TTT-Linear, with a linear model as the hidden state, and TTT-MLP, with a two-layer MLP.

## What it shows

- The TTT layer with a linear model, batch gradient descent with learning rate $1/2$ and zero initial state produces the same outputs as linear attention (Theorem 1); with the Nadaraya-Watson estimator as its nonparametric learner, it produces the same outputs as self-attention (Theorem 2).
- Mini-batch gradient descent over tokens (batch size $b$, $b=16$ in the experiments) parallelizes the inner update; a dual form that never materializes the intermediate states trains more than $5\times$ faster on the paper's TPUs.
- The self-supervised task is learned by the outer loop: the training and label views are learned low-rank projections of the token, which are the layer's own parameters, and the reconstruction is a squared error on them.
- At 125M to 1.3B parameters on the Pile at 2k, TTT-Linear has comparable perplexity to Mamba, the lines mostly overlapping, and TTT-MLP performs slightly worse under large FLOP budgets; at 8k both TTT-Linear and TTT-MLP perform significantly better than Mamba (Figures 2, 10). On Books3, Mamba is slightly better than TTT-Linear at 2k, while both perform better than Mamba at 32k (Figure 11).

## Limits

- TTT-MLP still faces challenges in memory I/O (abstract).
- The experiments are at up to 1.3B parameters on two document datasets with the Chinchilla recipe of the Mamba paper; no scaling law beyond that is claimed, and the paper does not observe a clean linear fit (Subsections 3.1 and 3.2).
- Whether the framework can produce instantiations that overcome its wall-clock cost or offer benefits outweighing it "remains to be seen" (Section 1).
