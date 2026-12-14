---
type: paper
title: "Crosslingual Generalization through Multitask Finetuning"
authors: [Niklas Muennighoff, Thomas Wang, Lintang Sutawika, Adam Roberts, Stella Biderman, Teven Le Scao, M Saiful Bari, Sheng Shen, Zheng-Xin Yong, Hailey Schoelkopf, Xiangru Tang, Dragomir Radev, Alham Fikri Aji, Khalid Almubarak, Samuel Albanie, Zaid Alyafeai, Albert Webson, Edward Raff, Colin Raffel]
year: 2023
venue: "Proceedings of the 61st Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), pp. 15991–16111"
arxiv: "2211.01786"
doi: 10.18653/v1/2023.acl-long.891
summary: "Applies multitask prompted finetuning to the multilingual BLOOM and mT5 model families, producing BLOOMZ and mT0, and introduces xP3, a composite of supervised datasets in 46 languages."
review: draft
---

## What it shows

- Multitask prompted finetuning (MTF) applied to the pretrained multilingual BLOOM and mT5 model families produces the finetuned variants BLOOMZ and mT0; finetuning large multilingual language models on English tasks with English prompts allows task generalization to non-English languages that appear only in the pretraining corpus (Abstract; Section 3.2).
- The finetuning corpus xP3 builds on the P3 task taxonomy and adds 30 new multilingual datasets, and extends XWinograd's Chinese samples from 16 to 504 with winograd schemas from CLUE; xP3 holds the same 46 natural languages and code as the ROOTS corpus, and 39% of its data is English, slightly more than the 30% of English data in ROOTS (Section 3.1).
- The finetuning computes the loss only on target tokens, downscaling each token's loss by the length of its target so that short and long targets carry the same weight; samples longer than 2048 tokens are skipped, packing trains on multiple samples at a time, and the final checkpoint is selected on validation performance (Section 3.2).
- BLOOMZ and BLOOMZ-P3 significantly improve over BLOOM and XGLM on held-out tasks, and mT0-13B, with an order of magnitude fewer parameters, is ahead of BLOOMZ-176B, which the paper attributes to the encoder-decoder architecture with a masked language modeling pretraining objective and to mT5's longer pretraining (1 trillion tokens against BLOOM's 366 billion) (Section 4.1).
- Finetuning on English-only P3 (BLOOMZ-P3) leads to better performance on non-English data than pretraining alone (Section 4.2, Figure 4), and finetuning on multilingual xP3 (BLOOMZ) further improves performance on both English and non-English tasks (Abstract; Section 4.1, Appendix §B).
- Finetuning on xP3mt, the variant with machine-translated prompts, significantly improves performance on human-written non-English prompts, at a cost on English prompts (Section 4.3, Table 1).
- The paper reports zero-shot generalization to tasks in languages the models have never intentionally seen, and conjectures that the models learn higher-level capabilities that are both task- and language-agnostic (Abstract; Section 4.2).
- Comparing models from 560 million up to 176 billion parameters, the performance gap between only pretraining and finetuning widens as parameters increase; multitask finetuning on billions of short targets biases models to produce short answers, which can hurt generative tasks, with a workaround of forcing a minimum generation length at inference (Section 4.4; Section 5).
- The released BLOOM(Z) models are under the RAIL license and the mT5/mT0 models under Apache 2.0 (Appendix C, Table 3); the 176B BLOOMZ checkpoint is `bigscience/bloomz`, finetuned on xP3 (Table 3).
- The final models are finetuned for the token counts of Table 6, early-stopped on validation performance: 2.09 billion tokens for BLOOMZ, against the 13 billion tokens of the finetuning budget (Section 3.2; Appendix G, Table 6).

## Limits

- The paper gives no architectural numbers of its own beyond "BLOOM models have 176 billion parameters" and "an architecture similar to GPT-3" (Figure 4; Section 3.2); the architecture of the released BLOOMZ weights is read from its configuration file and the BLOOM report and model card.
- The paper gives no finetuning optimizer, learning rate, batch size or schedule of its own; the BLOOM report (Table 3 of [[bigscience2022bloom]]) gives them for the same models.
- The paper states that BLOOM models were pretrained for "around 350 billion tokens" (Section 3.2), where the BLOOM report gives 366 billion tokens in all (Section 3.5 of [[bigscience2022bloom]]); the Section 4.1 comparison of mT5's pretraining with BLOOM's gives 366 billion.
- The evaluation of held-out tasks selects 5 prompts at random from PromptSource per dataset and reports the median, without tuning prompts on validation data (Section 3.2); the comparison with XGLM and mTk-Instruct is on the paper's own prompting style.