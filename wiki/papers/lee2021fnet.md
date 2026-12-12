---
type: paper
title: "FNet: Mixing Tokens with Fourier Transforms"
authors:
  - James Lee-Thorp
  - Joshua Ainslie
  - Ilya Eckstein
  - Santiago Ontañón
year: 2022
venue: "Proceedings of the 2022 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies (NAACL 2022)"
arxiv: "2105.03824"
doi: 10.18653/v1/2022.naacl-main.319
summary: "Replaces the self-attention sublayers of a Transformer encoder with unparameterized Fourier transforms (FNet), which reach 92-97% of BERT's GLUE accuracy while training 70-80% faster at 512-token input lengths."
review: draft
---

## What it shows

- Replacing the self-attention sublayer of a Transformer encoder with a standard, unparameterized 2D discrete Fourier transform (FNet) reaches 92-97% of the accuracy of BERT-Base and BERT-Large counterparts on the GLUE benchmark, while training 80% faster on GPUs and 70% faster on TPUs at 512-token input lengths.
- On the Long-Range Arena benchmark, FNet matches the accuracy of the most accurate efficient Transformers while being faster than all evaluated architectures across all sequence lengths on GPUs.
- Hybrid FNet models in which only the last two Fourier sublayers are replaced by self-attention reach 97-99% of their BERT counterparts' GLUE accuracy with limited speed degradation.

## Limits

The paper reports no theory about what the trained FNet computes; its claims are empirical, on text classification benchmarks, and the authors leave FNet decoders and encoder-decoder setups to future work.
