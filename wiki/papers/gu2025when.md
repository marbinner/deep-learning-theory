---
type: paper
title: "When Attention Sink Emerges in Language Models: An Empirical View"
authors: [Xiangming Gu, Tianyu Pang, Chao Du, Qian Liu, Fengzhuo Zhang, Cunxiao Du, Ye Wang, Min Lin]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2025 (Spotlight), as listed on the arXiv record"
arxiv: "2410.10781"
summary: Measures when attention sinks emerge in pre-trained language models, shows the sink acts as a key bias, and finds that relaxing the softmax normalisation removes it up to 1B parameters.
review: draft
---

## What it shows

- Shows that the first token acts as a key bias: in LLaMA3-8B Base the first token's hidden states have a much larger $\ell_2$ norm than the others while its keys and values have a much smaller one, and the cosine similarity between the first key and the other tokens' queries is what makes the dot products large, so the sink appears despite the small key norm (Figure 2).
- Introduces the threshold metric the source writes as `\textrm{Sink}_{k}^{\epsilon}` — after the visualisation of attention logits/scores that Xiao et al. (2023b) showed the phenomenon by, which the source calls intractable to measure quantitatively: the fraction of the blocks times the heads whose average attention on a token of a fixed position over a sequence of length $T$ exceeds the threshold, and selects a threshold of 0.3 and $T = 64$ as strict yet less sensitive to the token length (Figure 3); the metric and its code are what later work, including [[barbero2025why]], adopts.

> [!notation]
> - $T$ — the token length at which the metric is computed; the source fixes $T = 64$. The source writes the position of the measured token as a subscript of the metric and focuses on the first token.
- Shows attention sinks exist universally in open-sourced auto-regressive LMs across input domains and on random token sequences (Table 1, Left), that instruction tuning has no significant impact on the metric (Table 1, Right), and that the run they plot has the sink metric start to rise during pre-training between about 1k and 2k optimization steps under the default setup, even in Pythia-14M (Figure 4).
- Finds the emergence depends on optimization and data: it appears less obviously with small learning rates even when training steps are compensated, weight decay larger than the default of 0.1 encourages it up to 0.5–1.0 while much larger weight decay removes it (Table 2), and with less training data, the batch size and optimization steps fixed, the sink disappears (Figure 5).
- Finds the sink position follows the loss function and the data distribution: fixing a token in the second or third position of each chunk moves the sink there, resampling the first token of chunks keeps the sink on the first token with a metric larger than the default, and resampling the first two moves it to the second (Section 5), and prefix language modeling puts the sink on one of the prefix tokens (Figure 5).
- Proposes key biases — learnable key vectors with the value fixed at zero — as a design that moves the sink off the first token without massive activations, and shows value biases cannot (Table 4); removing the sink token, the key biases or the KV biases removes the sink at the first position but drops model performance.
- Finds the sink stems at least partially from tokens' inner dependence on attention scores under the softmax normalisation: replacing softmax attention with sigmoid attention without normalization keeps a comparable validation loss (3.10 against 3.07) but drops the sink metric from 45.11% to 2.46% at 1B parameters, with no massive activations and no training-stability issues in continued fine-tuning (Figure 8, Appendix E).
- Shows positional embedding does not affect the emergence: NoPE, absolute, learnable, relative and rotary embeddings all give the sink, with comparable validation losses (Table 3), and post-norm models still have the sink, with massive activations before the post-normalisation instead (Figure 7).

## Limits

The study is empirical and its models are small: the pre-training experiments use LLaMA-style models of roughly 60 million parameters (hidden dimension 768, 10 blocks, 8 heads) trained on 5B tokens of the Pile at context length 2048, and the scale-up is to 1B parameters. The threshold of 0.3 is a choice the paper defends only by the insensitivity of the metric to the token length, and it says there is no principled way to pick a threshold. The claim that the sink acts as a key bias is a reading of the cosine-similarity measurements and of the key-bias experiments, not a theorem; the paper states no result with a proof about why the sink forms. The relaxation to sigmoid attention is tested up to 1B parameters, and the paper does not claim it removes sinks at larger scales.