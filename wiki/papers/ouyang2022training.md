---
type: paper
title: "Training language models to follow instructions with human feedback"
authors: [Long Ouyang, Jeff Wu, Xu Jiang, Diogo Almeida, Carroll L. Wainwright, Pamela Mishkin, Chong Zhang, Sandhini Agarwal, Katarina Slama, Alex Ray, John Schulman, Jacob Hilton, Fraser Kelton, Luke Miller, Maddie Simens, Amanda Askell, Peter Welinder, Paul Christiano, Jan Leike, Ryan Lowe]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2203.02155"
summary: Fine-tunes GPT-3 with supervised learning on labeler demonstrations and with reinforcement learning from human feedback on labeler comparisons, producing the InstructGPT models, whose outputs labelers prefer to those of GPT-3.
review: draft
---

## What it shows

- Fine-tunes GPT-3 in three steps: supervised fine-tuning on about 13k labeler demonstrations, a 6B reward model trained on about 33k labeler-ranked prompts, each with 4 to 9 responses to rank, and proximal policy optimization of the policy against that reward model on about 31k prompts, with a per-token Kullback–Leibler penalty from the supervised model.
- Trains three model sizes, 1.3B, 6B and 175B parameters, all with the GPT-3 architecture; the 175B PPO-ptx model's outputs are preferred to those of 175B GPT-3 85 ± 3% of the time and to few-shot 175B GPT-3 71 ± 4% of the time.
- The 1.3B InstructGPT model's outputs are preferred to those of 175B GPT-3, despite having over 100 times fewer parameters.
- Mixing pretraining gradients into the PPO objective (PPO-ptx) reduces the regressions on public NLP datasets that the alignment procedure otherwise causes, without lowering labeler preference.
- Reports that InstructGPT is judged more truthful on TruthfulQA and, when instructed to produce a safe and respectful output, less toxic on RealToxicityPrompts than GPT-3; the toxicity advantage disappears when that instruction is removed, and the automatic Perspective scores are higher than GPT-3's when the model is explicitly prompted to be toxic. It reports no significant improvement on the Winogender and CrowS-Pairs bias measures.

## Limits

The paper's own limits section says the models are neither fully aligned nor fully safe: they still make up facts, generate toxic or biased content, and can fail to follow instructions, including instructions with false premises. It says the models are aligned to the preferences of a small group of mostly English-speaking labelers and of OpenAI's API customers, not to a broader notion of human values, and that they follow a user's instruction even when it could cause harm. The improvements are measured on the paper's prompt distribution and on public NLP datasets, and the paper reports no comparison on tasks outside those distributions beyond qualitative examples.
