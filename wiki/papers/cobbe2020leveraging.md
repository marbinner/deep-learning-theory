---
type: paper
title: "Leveraging Procedural Generation to Benchmark Reinforcement Learning"
authors: ["Karl Cobbe", "Christopher Hesse", "Jacob Hilton", "John Schulman"]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning, PMLR 119, pages 2048-2056"
arxiv: "1912.01588"
summary: "Introduces Procgen Benchmark, a suite of 16 procedurally generated game-like environments for measuring sample efficiency and generalization in reinforcement learning, and uses it to study training-set size and model size."
review: draft
---

## What it shows

- **The benchmark.** Procgen Benchmark is a suite of 16 unique environments designed to measure both sample efficiency and generalization in reinforcement learning. Procedural generation controls the level layout, the selection of game assets, the location and spawn times of entities, and other game-specific details; the state transition function is deterministic in all environments (Section 2, and its footnote).
- **The shared interface.** All environments use a discrete 15-dimensional action space and produce $64 \times 64 \times 3$ RGB observations, and some include no-op actions to fit that space (Section 2.1). All environments support easy and hard difficulty settings, which refer to the level distribution and not to individual levels (Section 2.1).
- **The protocols.** By default agents are trained with Proximal Policy Optimization for 200M timesteps; sample efficiency is measured by training and testing on the full distribution of levels, and generalization by training on a finite set of levels, 500 unless otherwise specified, and testing on the full distribution (Section 2.2). A single score across the suite is the mean normalized return, where each environment's raw expected return is rescaled by constants chosen to approximately bound it (Section 2.2).
- **Generalization findings.** Agents strongly overfit to small training sets in almost all cases, and need access to as many as 10,000 levels to close the generalization gap (Section 3.1). Training on a fixed sequence of levels gives an illusion of progress while test performance shows that the agents learned almost nothing about the level distribution (Section 3.2).
- **Model size.** Larger IMPALA convolutional architectures significantly improve both sample efficiency and generalization, and the small Nature-CNN model almost completely fails to train (Section 4).

## Limits

- The paper reports the generalization findings as experiments with PPO on the benchmark, not as theorems. It attributes a trend in which, past a certain threshold, training performance improves as the training set grows to the implicit curriculum provided by the level distribution (Section 3.1).
- Level solvability is not guaranteed: the procedural generation strives to make all levels solvable, and greater than 99% of levels are believed to be solvable in each environment (Section 2.1).
- The default experiments use the hard difficulty setting; the easy setting is reported separately and is recommended for those with limited compute (Sections 2.1 and 2.2).
