---
type: paper
title: "Tülu 3: Pushing Frontiers in Open Language Model Post-Training"
authors:
  - "Nathan Lambert"
  - "Jacob Morrison"
  - "Valentina Pyatkin"
  - "Shengyi Huang"
  - "Hamish Ivison"
  - "Faeze Brahman"
  - "Lester James V. Miranda"
  - "Alisa Liu"
  - "Nouha Dziri"
  - "Xinxi Lyu"
  - "Yuling Gu"
  - "Saumya Malik"
  - "Victoria Graf"
  - "Jena D. Hwang"
  - "Jiangjiang Yang"
  - "Ronan Le Bras"
  - "Oyvind Tafjord"
  - "Chris Wilhelm"
  - "Luca Soldaini"
  - "Noah A. Smith"
  - "Yizhong Wang"
  - "Pradeep Dasigi"
  - "Hannaneh Hajishirzi"
year: 2024
venue: "COLM 2025"
arxiv: "2411.15124"
summary: "The technical report of the Tülu 3 family of post-trained language models, which introduces reinforcement learning with verifiable rewards and gives its data, recipe and evaluation."
review: draft
---

## What it shows

- Introduces [[Reinforcement learning with verifiable rewards]] (RLVR): the RLHF objective with the learned reward model replaced by a verification function that gives a completion a fixed reward when it is verifiably correct and zero otherwise, optimized with PPO on prompts that have such a verifier (Section 6, Equations 7 and 8).
- Builds a verifiable prompt set of 29,946 prompts from the GSM8K and MATH training sets, whose answers are extracted and checked against the ground truth — exactly for GSM8K, and by the "flex" MATH evaluation logic for MATH — and from instruction-following prompts with a verifier for each constraint template (Section 6.1, Table 22).
- Trains Tülu 3 8B, 70B and 405B with RLVR after supervised fine-tuning and DPO. At 8B the final run improves all three of GSM8K, MATH and IFEval over the DPO checkpoint it starts from; at 70B the improvements in IFEval and MATH are more modest and there is no improvement in GSM8K; and the 405B run is trained on the MATH prompts only (Sections 6.2.1, 6.4 and 8.1, Table 23).
- Reports that initializing the value model of PPO from a general reward model gives the highest GSM8K score and also higher average scores over the evaluations, that the verifiable reward alone does better than adding the scores of a reward model to it, and that lowering the KL coefficient and so diverging further from the initial model tends to lower the average score (Section 6.2.1, Figures 20 to 22).
- Reports the rest of the Tülu 3 recipe: the supervised fine-tuning data and its ablations (Sections 3 and 4), preference tuning by length-normalized DPO on on-policy and off-policy pairs (Section 5), and a multi-task evaluation framework with development and unseen tests (Section 7).

## Limits

The RLVR experiments cover mathematics and exact instruction following, with answer matching or constraint verification as the signal; the source leaves verifiers for other domains, such as code execution, to future work (Section 6.1). The gains are measured on the three evaluations that the verifiers target, and the source reports that an increase in the average score across all evaluations is not guaranteed when the reward on the training prompts rises (Figure 19). The models are Tülu 3, built on Llama 3.1, at 8B, 70B and 405B parameters, and RLVR is applied to them after supervised fine-tuning and preference tuning (Section 6). The arXiv metadata of version 5 names the tenth author "Shane Lyu", where the paper's own author block names "Xinxi Lyu"; the note uses the paper's name, which is also the one the COLM 2025 proceedings give.
