---
type: paper
title: "Meta-World: A Benchmark and Evaluation for Multi-Task and Meta Reinforcement Learning"
authors: [Tianhe Yu, Deirdre Quillen, Zhanpeng He, Ryan Julian, Avnish Narayan, Hayden Shively, Adithya Bellathur, Karol Hausman, Chelsea Finn, Sergey Levine]
year: 2020
venue: "arXiv preprint arXiv:1910.10897, an update of the paper presented at the 3rd Conference on Robot Learning (CoRL 2019), published in Proceedings of Machine Learning Research 100:1094-1100"
arxiv: "1910.10897"
doi:
summary: "Introduces Meta-World, a benchmark of 50 qualitatively-distinct simulated tabletop manipulation tasks on a shared Sawyer arm, with five evaluation protocols and baseline results for multi-task and meta-RL methods."
review: draft
---

## What it shows

- It introduces [[Meta-World]]: a benchmark of $50$ qualitatively-distinct simulated manipulation tasks with everyday objects, all in a shared table-top environment with a simulated Sawyer arm, where each task is the tuple of a reward function, an initial object position and a target position (Sections 4.1 to 4.3).
- It reports the baseline evaluation (Section 5): on MT10 the multi-task SAC policy reaches about $68\%$ maximum success and multi-task PPO and TRPO about $30\%$; on MT50 the multi-task SAC and PPO policies reach about $35$ to $38\%$; on ML10 and ML45 the meta-RL baselines MAML and RL2 reach meta-test success rates of about $32\%$ to $40\%$ (Table 1). The paper concludes that current meta-RL methods cannot yet generalize effectively to entirely new tasks and do not even learn the meta-training tasks effectively when meta-trained across multiple distinct tasks (Section 6).

## Limits

- The benchmark is simulation only: image observations and sparse rewards are named as future work (Section 6).
- The tasks are single-arm tabletop manipulation; the paper describes no second agent and no multi-agent setting.
- The prose on the meta-RL baselines gives MAML and RL2 the success rates $35\%$ and $31\%$ on the ML10 test tasks (Section 5), while Table 1 gives MAML $31.6\%$ and RL2 $35.8\%$; the two readings of the prose do not agree with the table.
- The paper note keeps the record of the arXiv version it quotes (ten authors, the list of the arXiv v2 text); the CoRL 2019 / PMLR 100 publication it updates lists seven of them.