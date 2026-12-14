---
type: paper
title: "Improved Baselines with Visual Instruction Tuning"
authors: [Haotian Liu, Chunyuan Li, Yuheng Li, Yong Jae Lee]
year: 2024
venue: "Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR), 2024, pp. 26296-26306"
arxiv: "2310.03744"
doi: 10.1109/cvpr52733.2024.02484
aliases: ["LLaVA-1.5 paper"]
summary: "The report of LLaVA-1.5: a controlled study of the design choices of large multimodal models, whose MLP connector, CLIP-ViT-L-336px encoder and academic-task VQA data reach state-of-the-art across 11 benchmarks with 1.2M public samples."
review: draft
---

## What it shows

- Shows that replacing LLaVA's linear vision-language connector with a two-layer MLP improves the multimodal capabilities, in a controlled setting (Sections 3.3 "MLP vision-language connector" and Table 2).
- Establishes LLaVA-1.5 by combining the MLP connector with the CLIP-ViT-L-336px vision encoder at 336 by 336 pixel input, academic-task-oriented VQA data with response formatting prompts, the GQA dataset, ShareGPT data and the 13B language model (Sections 3.3 "Additional scaling" and "LLaVA-1.5", Table 2).
- Uses the latest Vicuna v1.5 as the base LLM, with the same hyperparameters as the original LLaVA except that the learning rate of pretraining is halved because of the MLP projection layer: batch sizes 256 for pretraining and 128 for fine-tuning, learning rates 1e-3 and 2e-5, cosine decay with 0.03 warmup ratio, weight decay 0, the AdamW optimizer, DeepSpeed stages 2 and 3 (Appendix A.3, Table 9).
- Reports that the 13B checkpoint uses 1.2M publicly available samples, finishes full training in about one day on a single 8-A100 node, and achieves state-of-the-art results across 11 benchmarks (Abstract).
- Reports that randomly sub-sampling the training data mixture of LLaVA-1.5 with a sampling ratio from 0.1 to 0.5 keeps the performance: with 50% of the samples the model maintains more than 98% of the full-dataset performance, and the performance remains steady from 50% down to 30% (Section 5.1). The Introduction states the same data-efficiency finding as downsampling by up to 75% without significant decrease (Introduction).

## Limits

- The report studies the design choices of large multimodal models in a controlled setting under the LLaVA framework (Abstract).
- The report's Abstract says the 13B checkpoint achieves state-of-the-art across 11 benchmarks, while Section 4.1 counts 12 benchmarks and Section 4.2 reports the best overall performance on 12 (Abstract, Sections 4.1 and 4.2); the paper does not reconcile the two numbers.
- The 1.2M sample count and the about-one-day training time are the report's own summary figures for the final checkpoint; the report's tables give the two stages' samples separately (558K pretraining in Table 2, the 665K instruction-tuning mixture of Table 7), whose sum 1,223K is the 1.2M rounded, and no table states the sum itself (Abstract, Tables 2 and 7, Appendix A.2).
- The higher-resolution exploration LLaVA-1.5-HD keeps the 224 by 224 pixel encoder and splits the image into grids, so it is a different model from LLaVA-1.5 (Section 3.4, Appendix A.1).