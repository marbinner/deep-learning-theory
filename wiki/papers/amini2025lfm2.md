---
type: paper
title: "LFM2 Technical Report"
authors: [Alexander Amini, Anna Banaszak, Harold Benoit, Arthur Böök, Tarek Dakhran, Song Duong, Alfred Eng, Fernando Fernandes, Marc Härkönen, Anne Harrington, Ramin Hasani, Saniya Karwa, Yuri Khrustalev, Maxime Labonne, Mathias Lechner, Valentine Lechner, Simon Lee, Zetian Li, Noel Loo, Jacob Marks, Edoardo Mosca, Samuel J. Paech, Paul Pak, Rom N. Parnichkun, Alex Quach, Ryan Rogers, Daniela Rus, Nayan Saxena, Bettina Schlager, Tim Seyde, Jimmy T. H. Smith, Aditya Tadimeti, Neehal Tumma]
year: 2025
venue: "arXiv preprint"
arxiv: "2511.23404"
summary: Introduces the LFM2 family of hybrid language models for on-device deployment, including the 8.3-billion-parameter mixture-of-experts LFM2-8B-A1B.
review: draft
---

## What it shows

- The LFM2 family is a hybrid backbone of gated short convolution blocks and a minority of grouped-query attention blocks, with SwiGLU feed-forward blocks, pre-norm RMSNorm, RoPE and QK-norm, selected by a hardware-in-the-loop architecture search under edge latency and memory constraints.
- LFM2-8B-A1B has 8.3 billion parameters in all and 1.5 billion active per token: 24 layers, a width of 2048, 32 query heads and 8 key and value heads of dimension 64, 6 attention blocks among 18 convolution blocks, and 32 experts per mixture-of-experts layer of which 4 act on each token, with the first two layers dense.
- The released LFM2-8B-A1B checkpoint is pretrained for 12T tokens at a context of 4096 and then mid-trained on 1T tokens at 32768, with next-token prediction and a tempered, decoupled Top-K knowledge distillation objective that uses LFM1-7B as the teacher; the mixture is 60% English, 25% multilingual and 15% code.
- Post-training is supervised fine-tuning, then a family of length-normalized direct alignment objectives on offline data with on-policy samples, then model merging.

## Limits

- The report gives neither the optimizer nor the batch size of pretraining, and describes the learning-rate schedule of the mid-training phase only as an accelerated decay; the AdamW settings and cosine decay it states are those of supervised fine-tuning (Section 4.2.2).
- The report does not state the precision of pretraining, whether the input and output embeddings are tied, or the number of shared experts, which the entry leaves empty.
- The released configuration file sets the longest position to 128000, whereas the report and the model card give a context of 32768 tokens.
