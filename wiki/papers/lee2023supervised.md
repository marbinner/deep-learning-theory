---
type: paper
title: "Supervised Pretraining Can Learn In-Context Reinforcement Learning"
authors: [Jonathan N. Lee, Annie Xie, Aldo Pacchiano, Yash Chandak, Chelsea Finn, Ofir Nachum, Emma Brunskill]
year: 2023
venue: "Advances in Neural Information Processing Systems (NeurIPS) 2023"
arxiv: "2306.14892"
summary: "Introduces Decision-Pretrained Transformers, which predict optimal actions from an in-context interaction dataset and thereby perform online exploration and offline decision-making."
review: draft
---

## What it shows

- Introduces Decision-Pretrained Transformer (DPT): pretrain a causal transformer by supervised prediction of an optimal action of a task given a query state and an in-context dataset of transitions from that task (Section 3, Eq. (2)).
- Finds that on five-armed Gaussian bandits DPT matches Thompson sampling offline and matches UCB and Thompson sampling in online cumulative regret, despite not being trained to explore; it also generalizes to unseen reward noise (Section 4, Figure 2).
- Finds that DPT generalizes to held-out goals in Dark Room, reaching an average return of 61.5 with random in-context datasets where the dataset averages 1.1, and that on image-based Miniworld it performs offline from random and expert datasets; the paper notes Miniworld has only four distinct tasks and the agent does not need to handle new tasks at test time (Section 5.2 and Appendix A).
- Proves that under a history-dependent modification of pretraining, consistency of the learned model and a compliant in-context dataset distribution, the trajectories of DPT have the same distribution as posterior sampling (Section 6, Theorem 1), and derives regret bounds in finite MDPs and linear bandits (Corollaries 6.2 and 6.3).

## Limits

- The main consistency assumption treats the pretrained model as fitting the pretraining distribution exactly and reasons only about its in-context behaviour.
- The theoretical equivalence of DPT and posterior sampling requires the history-dependent pretraining modification of Section 6.1; the authors call the original DPT for MDPs an approximation to it (Section 6.1 and Section 7).
- The pretraining procedure requires optimal action labels; the paper reports that actions from a PPO-trained policy work with a small loss of performance (Section 5.3 and Section 7).
