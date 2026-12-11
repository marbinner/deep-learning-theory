---
type: paper
title: "CodeGemma: Open Code Models Based on Gemma"
authors: [CodeGemma Team, Heri Zhao, Jeffrey Hui, Joshua Howland, Nam Nguyen, Siqi Zuo, Andrea Hu, Christopher A. Choquette-Choo, Jingyue Shen, Joe Kelley, Kshitij Bansal, Luke Vilnis, Mateo Wirth, Paul Michel, Peter Choy, Pratik Joshi, Ravin Kumar, Sarmad Hashmi, Shubham Agrawal, Zhitao Gong, Jane Fine, Tris Warkentin, Ale Jakse Hartman, Bin Ni, Kathy Korevec, Kelly Schaefer, Scott Huffman]
year: 2024
venue: "arXiv preprint"
arxiv: "2406.11409"
summary: Introduces the CodeGemma collection of open code models built on Gemma, their continued pretraining on code, their instruction tuning and their evaluation.
review: draft
---

## What it shows

- CodeGemma is a collection of open code models built on Google DeepMind's Gemma models; the 7B pretrained and instruction-tuned variants keep the Gemma architecture, and a 2B variant is trained for fast code infilling (Section 1).
- All CodeGemma v1.0 models are further trained on 500 billion tokens of primarily English language data from web documents, mathematics and code; the 7B models use an 80% code, 20% natural language mixture (Section 2.1).
- The pretrained models are trained with a fill-in-the-middle objective at an 80% rate in most models, with the control tokens `<|fim_prefix|>`, `<|fim_middle|>`, `<|fim_suffix|>` and `<|file_separator|>` (Section 2.2, Table 1).
- Training examples are packed by repository using a dependency graph and, for files outside it, unit tests beside their implementations (Section 2.3).
- The instruction-tuned 7B model is trained by supervised fine-tuning on mathematics datasets and synthetically generated code, followed by reinforcement learning from human feedback (Section 3).
- The release of 9 April 2024 contained all three models; a follow-up of 3 May 2024 updated the pretrained 2B and instruction-tuned 7B models (Section 1).

## Limits

- The report gives no architectural numbers of its own: it says that the models use the same architectures as the Gemma family, and the numbers of the released weights are read from their configuration file.
- The report does not give the optimizer, the learning-rate schedule, the batch size or the numerical precision of the continued pretraining.
- The report measures code completion, code generation and language capability on academic benchmarks; it contains no theorem about the models.
