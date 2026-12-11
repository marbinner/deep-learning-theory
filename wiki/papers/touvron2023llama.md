---
type: paper
title: "Llama 2: Open Foundation and Fine-Tuned Chat Models"
authors: [Hugo Touvron, Louis Martin, Kevin Stone, Peter Albert, Amjad Almahairi, Yasmine Babaei, Nikolay Bashlykov, Soumya Batra, Prajjwal Bhargava, Shruti Bhosale, Dan Bikel, Lukas Blecher, Cristian Canton Ferrer, Moya Chen, Guillem Cucurull, David Esiobu, Jude Fernandes, Jeremy Fu, Wenyin Fu, Brian Fuller, Cynthia Gao, Vedanuj Goswami, Naman Goyal, Anthony Hartshorn, Saghar Hosseini, Rui Hou, Hakan Inan, Marcin Kardas, Viktor Kerkez, Madian Khabsa, Isabel Kloumann, Artem Korenev, Punit Singh Koura, Marie-Anne Lachaux, Thibaut Lavril, Jenya Lee, Diana Liskovich, Yinghai Lu, Yuning Mao, Xavier Martinet, Todor Mihaylov, Pushkar Mishra, Igor Molybog, Yixin Nie, Andrew Poulton, Jeremy Reizenstein, Rashi Rungta, Kalyan Saladi, Alan Schelten, Ruan Silva, Eric Michael Smith, Ranjan Subramanian, Xiaoqing Ellen Tan, Binh Tang, Ross Taylor, Adina Williams, Jian Xiang Kuan, Puxin Xu, Zheng Yan, Iliyan Zarov, Yuchen Zhang, Angela Fan, Melanie Kambadur, Sharan Narang, Aurelien Rodriguez, Robert Stojnic, Sergey Edunov, Thomas Scialom]
year: 2023
venue: arXiv preprint
arxiv: "2307.09288"
summary: Introduces the Llama 2 family of pretrained and fine-tuned language models from 7B to 70B parameters, pretrained on 2 trillion tokens, and fine-tuned for dialogue with supervised fine-tuning and RLHF.
review: draft
---

## What it shows

- Releases the Llama 2 family: pretrained models in 7B, 13B and 70B parameters (and an unreleased 34B), trained on a new mix of publicly available data on 2 trillion tokens, with a context length doubled to 4096 tokens and grouped-query attention adopted for the 34B and 70B models (Section 1, Table 1).
- Describes the pretraining setup: the standard transformer architecture of Llama 1 with pre-normalization by RMSNorm, the SwiGLU activation and rotary positional embeddings; AdamW with decay rates 0.9 and 0.95 and eps $= 10^{-5}$, a cosine learning-rate schedule with 2000 warmup steps decaying to 10% of the peak, weight decay 0.1, gradient clipping 1.0, a global batch size of 4M tokens, and a byte-pair-encoding tokenizer of 32k tokens (Section 2.2).
- Fine-tunes the largest model for dialogue: supervised fine-tuning on 27,540 high-quality annotations plus public instruction data, then iterative RLHF with two reward models (helpfulness and safety), rejection sampling and Proximal Policy Optimization; the smaller chat models are fine-tuned on rejection-sampled data from the 70B model (Sections 3.1 to 3.3).
- Reports that Llama 2 70B outperforms the open-source base models it compares with on the grouped academic benchmarks, reaching 68.9 on MMLU and 51.2 on Big Bench Hard, and that Llama 2-Chat 70B has a win rate of 36% and a tie rate of 31.5% against ChatGPT on human helpfulness evaluations (Section 2.3, Table 3; Section 3.4.2).

## Limits

- The 34B model was trained but not released, for lack of time to red team it (Section 1).
- The human evaluations were run on a prompt set chosen by the authors, with content standards the paper itself says are likely to be biased towards the Llama 2-Chat models (Figure 3 caption; Section 3.4.2 "Limitations of human evaluations").
- The paper does not state the number of parameters of each Llama 2 model beyond the rounded 7B, 13B, 34B and 70B, does not state the training precision, and does not name the pre-training data beyond "a new mix of data from publicly available sources" (Sections 2.1 and 2.2).
