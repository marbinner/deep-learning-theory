---
type: paper
title: "DINOv2: Learning Robust Visual Features without Supervision"
authors: [Maxime Oquab, Timothée Darcet, Théo Moutakanni, Huy V. Vo, Marc Szafraniec, Vasil Khalidov, Pierre Fernandez, Daniel Haziza, Francisco Massa, Alaaeldin El-Nouby, Mahmoud Assran, Nicolas Ballas, Wojciech Galuba, Russell Howes, Po-Yao Huang, Shang-Wen Li, Ishan Misra, Michael Rabbat, Vasu Sharma, Gabriel Synnaeve, Hu Xu, Hervé Jégou, Julien Mairal, Patrick Labatut, Armand Joulin, Piotr Bojanowski]
year: 2024
venue: "Transactions on Machine Learning Research (TMLR), as listed on the TMLR paper list, January 2024 (reviewed on OpenReview, https://openreview.net/forum?id=a68SUt6zFt)"
arxiv: "2304.07193"
summary: "Pre-trains a 1.1-billion-parameter ViT-g on a curated collection of 142 million images with a self-supervised objective combining DINO and iBOT, and shows the frozen features transfer to image and pixel benchmarks without fine-tuning."
review: draft
---

## What it shows

- Self-supervised pre-training on curated data produces general-purpose visual features: a ViT with 1B parameters trained with the combined DINO and iBOT objective on LVD-142M, a curated collection of 142 million images, gives frozen features that surpass the best available general-purpose features, OpenCLIP, on most of the benchmarks at image and pixel levels (Abstract; Sections 1 and 6).
- The curated data pipeline matters: pre-training on LVD-142M beats 142 million uncurated images from the same source on most benchmarks, and is superior to ImageNet-22k on every benchmark but ImageNet-1k, where it matches it (Table 2).
- The training is accelerated and stabilized at scale by efficient implementations of stochastic depth and attention, sequence packing and FSDP mixed precision, with the model trained in float16 (Section 5).
- The largest ViT-g backbone, of 1.1 billion parameters, is released with the code and the pretrained models under the Apache 2.0 licence (Section 5); the released ViT-g was pre-trained for 625k iterations at a batch size of 3072 with AdamW, a learning rate warmup of 100k iterations and a weight decay cosine schedule (Table 16).

## Limits

- The paper evaluates the frozen features on established benchmarks; it does not claim the features are usable out of the box on every task, and it states that some modifications (LayerScale and stochastic depth) lower linear-probe performance even though they stabilize training (Table 1).
- The ViT-g uses an embedding dimension of 1536 with 24 heads of 64 dimensions, rather than the 1408 with 16 heads of 88 that Zhai et al. 2022 use, because the GPU hardware runs the attention and the matrix operations fastest at those multiples; the paper reports no significant difference in final accuracy between the two (Section 5).
- The paper's numbers for the ViT-g are for the model trained from scratch; the distilled models of the same paper use MLP feed-forward layers and are trained with the masking and the stochastic depth removed (Table 17, Table 16, Section 5).