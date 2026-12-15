---
type: paper
title: "Emerging Properties in Unified Multimodal Pretraining"
authors: ["Chaorui Deng", "Deyao Zhu", "Kunchang Li", "Chenhui Gou", "Feng Li", "Zeyu Wang", "Shu Zhong", "Weihao Yu", "Xiaonan Nie", "Ziang Song", "Guang Shi", "Haoqi Fan"]
year: 2025
venue: "arXiv preprint"
arxiv: "2505.14683"
doi:
summary: "BAGEL, an open-source unified multimodal model of a Mixture-of-Transformers of two experts sharing self-attention, pretrained on trillions of interleaved text, image, video and web tokens."
review: draft
---

## What it shows

- Introduces BAGEL (Scalable Generative Cognitive Model), an open-source unified foundation model that natively supports multimodal understanding and generation, pretrained on trillions of tokens curated from large-scale interleaved text, image, video and web data, with 7B active parameters and 14B total (Abstract, Section 1).
- Describes the architecture: a Mixture-of-Transformers (MoT) design of two full-size transformer experts, one for understanding and one for generation, that duplicate all trainable parameters of the Qwen2.5 backbone and operate on the same token sequence through shared self-attention at every layer, with hard routing by modality — the generation expert handles VAE tokens, the understanding expert text and ViT tokens — and identical FLOPs to a dense baseline despite the doubled parameter count (Section 1, Section 2.2, Section 2.4).
- States that the two experts use shared self-attention with a generalized causal mask: text tokens attend causally, vision tokens bidirectionally, and each modality split attends to all preceding splits; a two-layer MLP connector maps ViT features into the LLM space, the VAE of FLUX converts images to latents with downsample 8 and 16 latent channels, and a 2×2 patch embedding matches the LLM hidden dimension (Section 2.2).
- Gives the training recipe of Table 3: four stages — Alignment, Pre-training, Continued Training and Supervised Fine-tuning — with the AdamW optimizer at β₁ = 0.9, β₂ = 0.95 and ε = 1e-15, weight decay 0, gradient-norm clip 1.0, a cosine schedule in Alignment and constant rates in the other three, 2.5T seen tokens in pre-training, 2.6T in continued training and 72.7B in fine-tuning, and per-rank sequence packing into narrow length ranges (32K–36K then 40K–45K tokens); QK-Norm is added at the start of pre-training (Section 4, Table 3).
- Reports the pre-training data composition (Table 1): 400M text samples (0.4T tokens), 500M image-text-pair understanding samples (0.5T), 1600M image-text-pair generation samples (2.6T), 100M interleaved understanding samples (0.5T), 45M interleaved video samples (0.7T) and 20M interleaved web samples (0.4T).
- Reports that BAGEL outperforms top-tier open-source VLMs on standard multimodal-understanding leaderboards and delivers text-to-image quality competitive with leading public generators such as SD3 and FLUX.1-dev, and that scaling the interleaved pretraining produces emerging capabilities — free-form visual manipulation, future frame prediction, 3D manipulation, world navigation — that surface in a clear order as training scales (Abstract, Section 1, Section 5).
- Reports the ablation of transformer variants at 1.5B scale: the MoT variant consistently outperforms both the dense and the MoE (FFN-duplicated) designs on generation and understanding losses under identical hyperparameters and data, with the sampling ratio for generation and understanding data fixed at 4:1 (Section 2.4, Figure 3).
- Introduces IntelligentBench as a proxy task for the evaluation of free-form image manipulation ability, which requires complex multimodal reasoning and task composition, on which BAGEL attains 44.9 against 14.9 for Step1X-Edit and 55.3 with self-generated chain-of-thought (Section 5, Table 8).
- Reports that BAGEL extends to free-form visual manipulation, multiview synthesis and world navigation, capabilities that constitute "world-modeling" tasks beyond the scope of previous image-editing models, showcased qualitatively in Figure 1 (Section 1).

## Limits

The paper is a technical report on one model and gives no theorem. The comparisons are aggregate benchmark scores against models of other developers, and the ablations are carried out on a 1.5B LLM, not on the released 7B-active model: the ablation of the transformer design holds the sampling ratio for generation and understanding data fixed at 4:1 (Section 2.4, Figure 3), and the ablation of the data ratio varies that ratio from 50% to 80% on the same 1.5B LLM (Section 4.1, Figure 5). The paper gives no parameter count beyond "7B active parameters (14B total)", no per-layer numbers for the released model (the architecture of the backbone is only named as inherited from Qwen2.5), no precision of training, and no statement of how many tokens the model predicts at once; the released checkpoint's configuration is not discussed. The emerging-capability claims rest largely on qualitative examples and on the authors' own IntelligentBench. The paper cites and benchmarks against the Janus report, arXiv:2410.13848, for which the wiki has no paper note.