---
type: paper
title: "BEiT: BERT Pre-Training of Image Transformers"
authors:
  - "Hangbo Bao"
  - "Li Dong"
  - "Songhao Piao"
  - "Furu Wei"
year: 2022
venue: "International Conference on Learning Representations"
arxiv: "2106.08254"
url: "https://iclr.cc/virtual/2022/poster/6323"
aliases: ["BEiT paper", "BEiT: BERT Pre-Training of Image Transformers"]
summary: "Introduces BEiT, a vision transformer pretrained by masked image modeling: the discrete visual tokens of a VQ-VAE tokenizer are the targets of the masked patches, and the large size reaches 86.3% top-1 on ImageNet-1K after fine-tuning."
review: draft
---

## What it shows

- Introduces BEiT, a self-supervised vision representation model: each image is tokenized into discrete visual tokens by a pretrained tokenizer, roughly 40% of the patches are masked blockwise, and the encoder is trained to recover the visual tokens of the masked patches with a softmax over the token vocabulary (Section 2.3).
- States that the backbone follows the ViT architecture: patch embeddings, a prepended classification token, learnable 1D position embeddings and $L$ layers of transformer blocks (Section 2.2); the released weights instead take relative position biases, a disagreement recorded in the [[BEiT-L]] entry and in the Limits below.
- Gives the hyperparameters of the large size in Appendix G, Table 12: 24 layers, hidden size 1024, feed-forward inner width 4096, 16 attention heads of size 64, 16×16 patches, batch size 2048, Adam with $\beta_1 = 0.9$, $\beta_2 = 0.999$, peak learning rate 1.5e-3, cosine schedule with 10 warmup epochs, weight decay 0.05, stochastic depth 0.1, 800 epochs.
- Reports that BEiT-L (307M) reaches 85.2% top-1 on ImageNet-1K fine-tuned at 224×224 and BEiT384-L 86.3% at 384×384, obtained by scaling up the base size "same as ViT-L" (Section 3.1, Table 1); the linear-probe appendix counts the large size as 304M parameters (Appendix D).
- Pretrains on the training set of ImageNet-1K (about 1.2M images) at 224×224 resolution for about 500k steps (800 epochs) with batch size 2k, and fine-tunes the pretrained encoder on downstream tasks with one added task layer, as in BERT (Sections 2.5, 2.6).

> [!notation]
> - $\beta_1$, $\beta_2$ — the exponential decay rates of the first and second moment estimates of [[Adam]]; the source writes them `${\beta}_{1}$` and `${\beta}_{2}$`.

## Limits

- The paper pretrains on ImageNet-1K only; the released `microsoft/beit-large-patch16-224` checkpoint was instead pretrained on ImageNet-21k and then fine-tuned on ImageNet-2012, as its model card states.
- The paper's Section 2.2 describes learnable 1D position embeddings; the released configuration sets `use_absolute_position_embeddings` false and `use_relative_position_bias` true, so the released weights take per-layer relative position biases.
- The paper states no total parameter count of the large size in the main text (Table 1 gives 307M, Appendix D 304M); the count of the released tensors is given in the model entry.
- The image tokenizer is borrowed from a previous work (DALL-E's VQ-VAE, cited as [34]); its training is not part of this paper.