---
type: paper
title: "LLM.int8(): 8-bit Matrix Multiplication for Transformers at Scale"
authors: [Tim Dettmers, Mike Lewis, Younes Belkada, Luke Zettlemoyer]
year: 2022
venue: "Advances in Neural Information Processing Systems (NeurIPS 2022)"
arxiv: "2208.07339"
summary: Shows that 8-bit quantization of transformer language models degrades as they grow, traces the failure to a few large-magnitude outlier features, and recovers full precision with a mixed-precision decomposition.
review: draft
---

## What it shows

- Defines absmax and zeropoint quantization of an 8-bit tensor, and observes that a single scaling constant per tensor makes one outlier reduce the precision of every other value in it (Sections 2.1 and 3).
- Reports that absmax, row-wise and zeropoint 8-bit quantization lose perplexity as transformer language models scale from 125M to 13B parameters, while the paper's method, LLM.int8(), keeps the 32-bit perplexity at every size it tests (Section 3.4 and Table 1).
- Finds large-magnitude outlier features in pretrained transformers: at 6.7B parameters, about 150,000 outliers occur per 2048-token sequence but they are concentrated in only six feature dimensions, and setting them to zero increases validation perplexity by 600 to 1000% while removing the same number of random features changes it by about 0.1% (Sections 4.1 and 4.2).
- Attributes the failure of 8-bit quantization at scale to the range of the quantization distribution becoming too large, so that most quantization bins are empty and small values are quantized to zero, and proposes mixed-precision decomposition that multiplies the outlier feature dimensions in 16 bits and the other 99.9% of values in 8 bits (Sections 3.2 and 4.2).
- Reports that LLM.int8() keeps the zeroshot accuracy of OPT models from 125M to 175B parameters (Section 3.4 and Figure 1) and reduces the memory footprint of a 176B model by a factor of 1.96 (Section 3).

## Limits

- The study is of the Int8 data type only, and the paper says 8-bit floating-point formats are left out because the GPUs and TPUs it uses do not support them.
- The largest model quantized is 175B parameters, and the paper leaves open whether other emergent properties would disrupt the method at larger scales.
- The outlier thresholds, a magnitude of at least 6, at least 25% of layers and at least 6% of sequence dimensions, are chosen by the authors so that the detection picks one outlier in their smallest model; they are a definition used for the analysis and not a theorem about transformers.
- The paper studies inference and does not establish that 8-bit training or fine-tuning at scale preserves performance.
