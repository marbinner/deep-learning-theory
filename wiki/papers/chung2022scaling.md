---
type: paper
title: "Scaling Instruction-Finetuned Language Models"
authors: [Hyung Won Chung, Le Hou, Shayne Longpre, Barret Zoph, Yi Tay, William Fedus, Yunxuan Li, Xuezhi Wang, Mostafa Dehghani, Siddhartha Brahma, Albert Webson, Shixiang Shane Gu, Zhuyun Dai, Mirac Suzgun, Xinyun Chen, Aakanksha Chowdhery, Alex Castro-Ros, Marie Pellat, Kevin Robinson, Dasha Valter, Sharan Narang, Gaurav Mishra, Adams Yu, Vincent Zhao, Yanping Huang, Andrew M. Dai, Hongkun Yu, Slav Petrov, Ed H. Chi, Jeff Dean, Jacob Devlin, Adam Roberts, Denny Zhou, Quoc V. Le, Jason Wei]
year: 2022
venue: arXiv preprint
arxiv: "2210.11416"
summary: Scales instruction finetuning in tasks, model size and chain-of-thought data, and introduces Flan-PaLM and the publicly released Flan-T5 checkpoints, instruction-finetuned from T5 1.1 LM-adapted models.
review: draft
---

## What it shows

- Instruction finetuning on a collection of datasets phrased as instructions improves performance and generalization to unseen tasks across model classes (PaLM, T5, U-PaLM), prompting setups (zero-shot, few-shot, chain-of-thought) and benchmarks (MMLU, BBH, TyDiQA, MGSM) (abstract).
- Scaling the number of finetuning tasks and the size of the model both improve performance on held-out tasks, with most of the task gain up to 282 tasks and diminishing returns beyond (Section 3).
- Finetuning on just nine chain-of-thought datasets in the mixture improves performance on all evaluations, while finetuning on non-chain-of-thought data alone degrades chain-of-thought performance (Section 4).
- Flan-PaLM 540B outperforms PaLM 540B by 9.4% on average and reaches 75.2% on five-shot MMLU with chain-of-thought prompting and self-consistency (Section 4.1, Table 4).
- The Flan-T5 checkpoints, instruction-finetuned from T5 1.1 LM-adapted models at five sizes from 80M to 11B parameters, have strong zero-shot, few-shot and chain-of-thought abilities and outperform prior public checkpoints such as T5; Flan-T5-XXL outperforms T5-XXL by 26.6 points on the normalized average of the held-out benchmarks (Sections 1, 5, Table 5).
- The finetuning procedure ("Flan") uses a constant learning-rate schedule and the Adafactor optimizer, packs examples into sequences, and takes only a small fraction of the pre-training compute: 0.2% for Flan-PaLM 540B and Flan-T5-XXL (Sections 2.2, 7, Table 2).

## Limits

The paper is an empirical study of instruction finetuning on benchmark suites it evaluates on; it proves nothing. The scaling curves are fits over a limited range of model sizes and task counts. The chain-of-thought ablation rests on one mixture of nine datasets. The evaluation benchmarks are held out from the finetuning mixture, but the GSM8K training set is included in it (Section 4.1). The Flan-T5 results compare against LM-adapted T5 baselines, not against every public checkpoint.
