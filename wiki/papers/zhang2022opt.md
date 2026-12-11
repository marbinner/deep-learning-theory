---
type: paper
title: "OPT: Open Pre-trained Transformer Language Models"
authors: [Susan Zhang, Stephen Roller, Naman Goyal, Mikel Artetxe, Moya Chen, Shuohui Chen, Christopher Dewan, Mona Diab, Xian Li, Xi Victoria Lin, Todor Mihaylov, Myle Ott, Sam Shleifer, Kurt Shuster, Daniel Simig, Punit Singh Koura, Anjali Sridhar, Tianlu Wang, Luke Zettlemoyer]
year: 2022
venue: "arXiv preprint"
arxiv: "2205.01068"
summary: Introduces the OPT suite of decoder-only pre-trained Transformer language models from 125M to 175B parameters, reports the architecture and training of OPT-175B, and evaluates it against GPT-3.
review: draft
---

## What it shows

- OPT is a suite of decoder-only pre-trained Transformer language models from 125 million to 175 billion parameters, trained to roughly match the sizes and performance of the GPT-3 class (Section 1 and Table 1).
- OPT-175B has 96 layers, 96 attention heads and an embedding size of 12,288, and was trained with AdamW, a linear learning-rate schedule with a warmup over the first 2,000 steps and a decay to 10% of the maximum rate over 300 billion tokens, a batch size of 2 million tokens, ReLU activations and a sequence length of 2,048 (Sections 2.1 and 2.2, Table 1).
- The pre-training corpus is a union of the RoBERTa datasets, a subset of the Pile and Pushshift.io Reddit, about 180 billion tokens or 800 GB (Section 2.3 and Appendix C).
- The report states that OPT-175B is comparable to GPT-3 while requiring one seventh of the carbon footprint to develop, and reports zero- and few-shot evaluations, dialogue evaluations and bias and toxicity evaluations (Abstract; Sections 3 and 4).
- All models from 125M to 66B parameters were released, and full research access to OPT-175B is provided on request (Section 1).

## Limits

- The 175B weights are gated: the report says that access is granted to academic, government, civil-society and industry-research researchers on request (Section 1), and the model card gives a non-commercial licence (Appendix D).
- Section 2.1 says that the suite has eight models, but Table 1 lists nine rows, from 125M to 175B (125M, 350M, 1.3B, 2.7B, 6.7B, 13B, 30B, 66B and 175B); the report does not say which count is right.
- The report gives the number of layers, attention heads and embedding size in Table 1, but not the feed-forward width, the head dimension or the vocabulary size; the entry reads these from the configuration published for the 175B weights. The context length is the sequence length of 2,048 in Section 2.2.
- The report does not give an exact parameter count: it calls the model 175B throughout.
- The training run required mid-flight changes to the learning rate after loss divergences, a lowering of gradient clipping from 1.0 to 0.3 early in training, and manual restarts after hardware failures (Section 2.5); Figure 1 shows the empirical schedule.
