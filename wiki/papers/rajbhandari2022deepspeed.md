---
type: paper
title: "DeepSpeed-MoE: Advancing Mixture-of-Experts Inference and Training to Power Next-Generation AI Scale"
authors: [Samyam Rajbhandari, Conglong Li, Zhewei Yao, Minjia Zhang, Reza Yazdani Aminabadi, Ammar Ahmad Awan, Jeff Rasley, Yuxiong He]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning, PMLR 162:18332–18346, 2022"
arxiv: "2201.05596"
summary: "Presents DeepSpeed-MoE, an MoE training and inference solution whose PR-MoE architecture adds top-1 gated experts to GPT-style models and keeps a fixed residual MLP beside a chosen expert."
review: draft
---

## What it shows

- Expands MoE to autoregressive NLG by adding 128 top-1 gated experts to every other feed-forward layer of GPT-style models of 350M, 1.3B and 6.7B parameters, so that each token activates one expert and the training cost per token stays that of the dense base model (Section 3.1).
- Reports that a 1.3B-base MoE model reaches the quality of a 6.7B dense model at about one fifth of the training cost, an effective 5x reduction (Section 3.4), and that top-2 gating gives some convergence improvement over top-1 but only a diminishing return, at a large training computation and communication overhead (Section 3.1).
- Introduces PR-MoE, which puts more experts in the last layers than in the earlier ones and, in its residual part, sends every token through one fixed MLP module and one chosen expert added to its output, treating the expert as an error-correction term; Residual-MoE matches Top2-MoE in quality while training more than 10% faster because it moves less data (Section 4.1).
- Distills the PR-MoE models into smaller Mixture-of-Students models, each expert branch of the student having a smaller depth than the teacher's, and reports that PR-MoE and MoS together reduce the MoE model size by up to 3.7x at inference while retaining the model accuracy (Section 4.2; the students are built by reducing the depth of two PR-MoE teachers to 21 layers).
- Describes the DeepSpeed-MoE inference system, which reports up to 7.3x lower latency and up to 7.3x higher throughput than the PyTorch baseline, for MoE models of 107 billion to 2 trillion parameters, and inferencing a trillion-parameter MoE model under 25 ms (Section 5.5.2, Figure 11; the abstract of the paper states the same 7.3x as being against existing MoE inference solutions); against quality-equivalent dense models served with PyTorch, the trillion-scale PR-MoE+MoS model is 4.5x faster and 9x cheaper than a 175-billion-parameter dense model, where at the billion scale the same comparison is 2.4x (Sections 5.5.4, Figures 14–15).

## Limits

The paper is a systems and architecture paper: its results are measurements on models it trained itself, at the sizes it trained them (up to about a trillion parameters for inference, up to 6.7B dense base models for training), and its speedups are against the MoE inference and training stacks of 2021–2022, not theoretical bounds. The quality comparisons against its own dense and MoE models are of models trained on the same 300B-token corpus (Section 3.2); the comparison with the related works carries the paper's own caveat that their training data and hyper-parameters are not the same (Section 3.3). The trillion-scale comparison with a dense model assumes the quality equivalence of the two models, projected from the billion-scale experiments and from the published literature rather than measured (Section 5.5.4, Figure 15).
