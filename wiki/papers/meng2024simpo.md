---
type: paper
title: "SimPO: Simple Preference Optimization with a Reference-Free Reward"
authors: ["Yu Meng", "Mengzhou Xia", "Danqi Chen"]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024), Main Conference Track"
summary: "Introduces SimPO: an offline preference optimization objective whose implicit reward is the length-normalized average log probability of a response and whose Bradley-Terry objective carries a target reward margin, with no reference model."
arxiv: "2405.14734"
doi: 10.52202/079017-3946
review: draft
---

Introduces SimPO, an offline preference optimization algorithm whose implicit reward is the length-normalized average log probability of a response under the policy, so that no reference model is kept, and whose Bradley–Terry objective carries a target reward margin that the reward of the preferred response must exceed over that of the dispreferred one (Eq. (6)). The paper compares it with [[Direct preference optimization]] and its variants on base and instruction-tuned Mistral, Llama 3 and Gemma 2 models, and evaluates on AlpacaEval 2, MT-Bench and Arena-Hard.
