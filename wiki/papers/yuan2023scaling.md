---
type: paper
title: "Scaling Relationship on Learning Mathematical Reasoning with Large Language Models"
authors: [Zheng Yuan, Hongyi Yuan, Chengpeng Li, Guanting Dong, Keming Lu, Chuanqi Tan, Chang Zhou, Jingren Zhou]
year: 2023
venue: "arXiv preprint"
arxiv: "2308.01825"
summary: "Studies how the pre-training loss and the amounts of supervised and augmented data set a supervised LLM's math reasoning accuracy, and proposes rejection sampling fine-tuning, fine-tuning on the correct paths the model samples itself."
review: draft
---

## What it shows

- Fine-tuning LLaMA and LLaMA-2 on the GSM8K training set raises the accuracy over in-context learning, and the SFT and ICL accuracy fall roughly linearly with the pre-training loss over the range of losses studied (Section 3.1, Figure 2).
- With supervised data downsampled to fractions of the GSM8K training set, the SFT accuracy grows log-linearly with the amount of data, and better pre-trained models improve less when it doubles (Section 3.2, Figure 3).
- Rejection sampling fine-tuning (RFT), which fine-tunes a pre-trained LLM on the correct, deduplicated reasoning paths that an SFT model samples for the training questions, raises the accuracy over SFT: with samples from several models, LLaMA-7B goes from 35.9 to 49.3 and LLaMA2-13B from 50.0 to 55.4 on GSM8K, while with samples from one model the 33B model does not improve over SFT (Sections 3.3 and 4.2, Tables 1 and 3, Figure 5).
- The number of distinct reasoning paths per question, which grows slowly as the sampling count $k$ grows, is the key factor of how much RFT improves the accuracy, and RFT brings more improvement to less performant models (Sections 3.3 and 4.2, Tables 1 and 2, Figures 4 and 5).

## Limits

- The evidence is on GSM8K and on the LLaMA and LLaMA-2 family of models, at 7B to 70B parameters; the paper does not regress any scaling law, because the pre-training losses, ICL prompts and SFT settings of the models it compares are not aligned (Section 7).
- The paper does not test RFT with samples from the 65B and 70B LLaMA models themselves, and its comparison of pre-training losses spans different pre-training datasets and tokenizers (Sections 3.1, 7 and Appendix B).