---
type: paper
title: "Self-Rewarding Language Models"
authors: [Weizhe Yuan, Richard Yuanzhe Pang, Kyunghyun Cho, Xian Li, Sainbayar Sukhbaatar, Jing Xu, Jason Weston]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning, PMLR 235:57905-57923"
arxiv: "2401.10020"
summary: "A training loop in which the language model judges its own generations by LLM-as-a-Judge prompting, scores them, and improves by iterative preference optimization on its own judgements."
review: draft
---

## What it shows

- A language model provides its own rewards during training by LLM-as-a-Judge prompting, where the model itself judges the quality of its own generations and provides the score (Abstract).
- Under iterative DPO training, not only does instruction following ability improve, but also the ability to provide high-quality rewards to itself (Abstract).
- Fine-tuning Llama 2 70B on three iterations of the approach yields a model that outperforms many existing systems on the AlpacaEval 2.0 leaderboard, including Claude 2, Gemini Pro, and GPT-4 0613 (Abstract).

## Limits

- The paper ran three iterations in a single setting and does not establish scaling laws for the effect; it observes an increase in the length of generations and says whether reward-hacking can happen within its framework is a question for further study (Section 6).