---
type: paper
title: "Multitask Prompted Training Enables Zero-Shot Task Generalization"
authors: [Victor Sanh, Albert Webson, Colin Raffel, Stephen H. Bach, Lintang Sutawika, Zaid Alyafeai, Antoine Chaffin, Arnaud Stiegler, Teven Le Scao, Arun Raja, Manan Dey, M Saiful Bari, Canwen Xu, Urmish Thakker, Shanya Sharma Sharma, Eliza Szczechla, Taewoon Kim, Gunjan Chhablani, Nihal Nayak, Debajyoti Datta, Jonathan Chang, Mike Tian-Jian Jiang, Han Wang, Matteo Manica, Sheng Shen, Zheng Xin Yong, Harshit Pandey, Rachel Bawden, Thomas Wang, Trishala Neeraj, Jos Rozen, Abheesht Sharma, Andrea Santilli, Thibault Fevry, Jason Alan Fries, Ryan Teehan, Tali Bers, Stella Biderman, Leo Gao, Thomas Wolf, Alexander M. Rush]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2022, Spotlight"
arxiv: "2110.08207"
summary: "Introduces multitask prompted training: fine-tuning an 11B LM-adapted T5 on 39 prompted datasets, which lets T0 match or exceed every GPT-3 model on 9 of 11 held-out datasets while being about 16 times smaller."
review: draft
---

## What it shows

- Fine-tuning a pretrained encoder-decoder model on a multitask mixture of datasets phrased as natural-language prompts — "multitask prompted training" — induces zero-shot generalization to completely held-out tasks: T0 matches or exceeds the performance of all GPT-3 models on 9 of the 11 held-out datasets of four tasks (natural language inference, coreference resolution, word-sense disambiguation and sentence completion), despite being about 16 times smaller (Section 6.1; the abstract).
- The model is the 11-billion-parameter version of the LM-adapted T5 of Lester et al. (2021), "T5+LM", fine-tuned on the multitask mixture; T5+LM is T5 pre-trained with a masked language modeling-style objective on 1T tokens from C4 and then trained on 100B additional tokens from C4 under a standard language modeling objective (Section 5, "Model" and "Training").
- The mixture is built from the Public Pool of Prompts (P3), 2,073 prompts for 177 datasets collected through an open call with 36 contributors; T0 is trained on 39 datasets, T0+ adds GPT-3's evaluation datasets (49 in all), and T0++ further adds SuperGLUE datasets except RTE and CB (55) (Sections 4, 5 and 6.2).
- Training on more prompts per dataset improves both the median and the robustness of zero-shot performance: T0 is trained at $p = 8.03$ prompts per dataset on average, and increasing $p$ from 1 to 5.7 raises the median on 8 of 11 held-out datasets and lowers the interquartile range on 7 of 11 (Section 6.2); training on more datasets raises the median but does not consistently lower the spread.
- At least one T0 variant outperforms all the decoder-only baseline models on every BIG-bench task of the evaluated subset except StrategyQA (Section 6.1); T0 is better than FLAN on CB and RTE, similar on Story Cloze and COPA, and worse on Winogrande and ANLI, while T0++ outperforms FLAN on CB, RTE and COPA and matches it on Winogrande and ANLI — both over 10 times smaller than FLAN (137B) (Section 7).

## Limits

- The comparison with GPT-3 is on the median across all P3 prompts of each dataset, while Brown et al. (2020) report a single, manually tuned prompt per dataset; the paper notes this asymmetry when it compares robustness on RTE (Sections 6.1 and 6.2).
- Checkpoint selection uses the validation splits of the training datasets, which the paper argues still satisfies the true zero-shot setting because no held-out task example is used (Section 5).
- T0 underperforms GPT-3 on Winogrande and HellaSwag, as does FLAN; the paper attributes this in part to the conjecture that for tasks formatted as sentence completion, adding task instructions to prompts is "largely redundant", and reevaluating HellaSwag without instructions raises its median from 33.65% to 57.93% (Section 7).
- The models are trained on English datasets only and the paper excludes non-English datasets and those needing special domain knowledge (Section 3); the model card states that the tokenization prevents inference on code or non-English text.
- The paper does not report a parameter-count ablation for T0 itself: T0 (3B), initialized from the 3B T5+LM, is the only other size, with results in Appendix F.