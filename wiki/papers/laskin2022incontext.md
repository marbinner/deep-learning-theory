---
type: paper
title: "In-context Reinforcement Learning with Algorithm Distillation"
authors: [Michael Laskin, Luyu Wang, Junhyuk Oh, Emilio Parisotto, Stephen Spencer, Richie Steigerwald, DJ Strouse, Steven Hansen, Angelos Filos, Ethan Brooks, Maxime Gazeau, Himanshu Sahni, Satinder Singh, Volodymyr Mnih]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2210.14215"
summary: "Distills the learning histories of RL algorithms into a causal transformer that improves its policy in context across episodes without updating its weights."
review: draft
---

## What it shows

- Proposes Algorithm Distillation (AD): collect learning histories of an RL algorithm across many tasks, then train a causal transformer by autoregressive action prediction on multi-episode subsequences (Section 3.1).
- Finds that AD improves its policy in context, with fixed parameters, on Adversarial Bandit, Dark Room, Dark Room (Hard), Dark Key-to-Door and DMLab Watermaze, with sparse rewards, combinatorial task structure and pixel observations (Sections 4 and 5).
- Finds that multi-episode context of 2 to 4 episodes is necessary for near-optimal in-context RL on Dark Room; signs appear when the context is about one episode long (Section 5, Figure 7).
- Finds that AD is more data-efficient than the source algorithm that generated its learning histories, in both distributed and single-stream settings (Section 5 and Appendix I), while the source can reach slightly higher asymptotic performance.

## Limits

- The paper's stated main limitation is that most RL environments of interest have long episodes, and modeling multi-episodic context requires more powerful long-horizon sequential models than those considered (Section 7).
- The transformer is trained by supervised prediction of the source algorithm's actions; the paper reports that the learned in-context algorithm is more data-efficient than the source algorithm, and that the source algorithm achieves slightly higher asymptotic performance (Section 5 and Appendix I).
