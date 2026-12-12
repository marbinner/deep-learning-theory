---
type: paper
title: "Falcon Mamba: The First Competitive Attention-free 7B Language Model"
authors: ["Jingwei Zuo", "Maksim Velikanov", "Dhia Eddine Rhaiem", "Ilyas Chahed", "Younes Belkada", "Guillaume Kunsch", "Hakim Hacid"]
year: 2024
venue: "arXiv preprint"
arxiv: "2410.05355"
summary: The technical report of Falcon Mamba 7B, the Technology Innovation Institute's language model built purely on the Mamba architecture, pretrained on 5.8 trillion tokens and reported competitive with Transformer models of a similar scale.
review: draft
---

## What it shows

- **Falcon Mamba 7B is a pure Mamba model that is competitive with Transformers of a similar scale** (Abstract, Sections 1 and 4.1): on the Hugging Face Leaderboard v1 and v2 benchmarks it matches or surpasses Llama3.1 8B, Mistral 7B and Falcon2 11B, is on par with Gemma 7B, and outperforms RecurrentGemma 9B and RWKV-v6 Finch 7B/14B; on Leaderboard v2 it is the best-performing Mamba model at this scale.
- **The architecture is Mamba with extra normalization for stability** (Section 2): the model follows Mamba (Gu & Dao, 2023), with 64 layers, model dimension 4096, expansion factor 2, vocabulary 65024, convolution width 4, step-size projection 16 and state dimension 16, and 7.27B parameters in all; the input and output embeddings are untied. RMSNorm layers are added after B, C and Δ of each block — the input, output and step-size parameters of the state-space model — which the authors report gives a more stable training loss than the alternatives they tried.
- **The model was pretrained on 5.8 trillion tokens** (Abstract, Sections 3.1 and 3.2) with AdamW (momentum parameters 0.9 and 0.95, numerical-stability constant 1e-8, weight decay 0.1), a warmup-stable-decay schedule at a peak learning rate of $6.4\times 10^{-4}$ with the batch size ramped from 128 to 2048 over the first 50GT and kept at its noise temperature by batch scaling, on 256 H100 GPUs.
- **The pretraining data is mostly Falcon2-11B data, with web data mainly from RefinedWeb, without multilingual data** (Section 3.2): the corpus is mostly the data of Falcon2-11B; its web data is mainly RefinedWeb, with curated data (books, scientific publications, patents, conversations), code from The Stack and math from Proof-Pile-2, and the Falcon tokenizer; the sequence length grows from 2048 to 8192 over four constant-learning-rate stages, and a small portion of multitask instruction data is used in the decay stage.
- **The pure Mamba design keeps constant memory and throughput in long generation** (Section 4.2): at a prompt of length 1 and up to 130k generated tokens on one H100, Falcon Mamba 7B holds a constant throughput with no growth of peak CUDA memory, where Mistral 7B's peak memory grows linearly.
- **The weights are open** (Section 5.2): the model, including the pre-decay checkpoint, is released under the Falcon Mamba 7B TII License, described as a permissive Apache 2.0-based license with an acceptable use policy.

## Limits

- The benchmark comparisons are on the Hugging Face Leaderboard v1 and v2 tasks at one scale, with some competitor results taken from the leaderboards or from other papers rather than rerun (Section 4.1).
- The report itself notes that the model shows potentially some limitations in in-context learning compared to Transformers, and that long-sequence understanding was not emphasized in its training, which featured rather medium 8k context (Section 6).
- It is a technical report: it states no theory of the architecture, and its claims of stability and of the effect of its design choices are observations of the authors' training runs (Sections 2 and 3.1).
