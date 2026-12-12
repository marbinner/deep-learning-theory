---
type: paper
title: "Introducing MPT-7B: A New Standard for Open-Source, Commercially Usable LLMs"
authors: [The MosaicML NLP Team]
year: 2023
venue: "MosaicML blog"
url: "https://www.mosaicml.com/blog/mpt-7b"
summary: MosaicML's technical report on MPT-7B of 5 May 2023, a 6.7-billion-parameter decoder-style transformer with ALiBi and FlashAttention, trained on 1 trillion tokens of text and code and released with open weights under the Apache 2.0 licence.
aliases: [mpt7breport, mosaicmlintroducing]
review: draft
---

The post is published on MosaicML's site on 5 May 2023, where the Databricks blog now carries it, and is not on arXiv; it is the technical report of the MPT series, written when MosaicML was an independent company and Databricks had not yet acquired it. The page is readable by the tool, so the passages quoted in the wiki were copied from it.

## What it shows

- MPT-7B is a decoder-style transformer with 6.7 billion parameters, trained from scratch on 1 trillion tokens of text and code curated by MosaicML's data team, open-sourced for commercial use under the Apache 2.0 licence; the post says it matches the quality of LLaMA-7B on academic tasks (MPT-7B Base; Table 1).
- The MPT models are GPT-style decoder-only transformers whose improvements are performance-optimized layer implementations, architecture changes that give greater training stability, and the replacement of positional embeddings with ALiBi, which removes the context length limit; the base model includes FlashAttention for fast training and inference (Introducing the Mosaic Pretrained Transformers; MPT-7B Base).
- The pretraining data is a MosaicML-curated mix of ten open-source corpora — the English subset of mC4, a semantic-deduplicated C4, CommonCrawl, arXiv, Wikipedia, Books and StackExchange subsets of RedPajama, The Stack Dedup in 18 programming languages at 10% of the tokens, the Markdown component of The Stack Dedup treated as a separate natural-language subset, and the Semantic Scholar ORC filtered to 9.9 million papers — tokenized with the EleutherAI GPT-NeoX-20B tokenizer, whose 50,257-token vocabulary the model enlarges to 50,432, a multiple of 128 with tokens left for later UL2 training (Data; Tokenizer; Appendix Data).
- The base model was trained in about 9.5 days on 440 A100-40GB GPUs at a cost of about $200k, with PyTorch FSDP and no tensor or pipeline parallelism, and the run met four hardware failures that the platform detected and resumed from automatically, with no loss spikes and no human intervention (Training Compute; Training Stability).
- MPT models use ALiBi rather than positional embeddings, which the authors found improved resilience to loss spikes, and are trained with the Lion optimizer rather than AdamW, which the post says gives stable update magnitudes and halves the optimizer state memory (Training Stability).
- MPT-7B-StoryWriter-65k+ is MPT-7B finetuned for 2,500 steps on 65k-token excerpts of fiction books from the books3 corpus with a next-token-prediction objective; ALiBi lets it read inputs beyond its training length, up to 84k tokens in the authors' tests. MPT-7B-Instruct is MPT-7B finetuned on an aggregate of Databricks Dolly-15k and a subset of Anthropic's Helpful and Harmless, released as mosaicml/dolly_hhrlhf, and MPT-7B-Chat on ShareGPT-Vicuna, HC3, Alpaca, Helpful and Harmless and Evol-Instruct (the variant sections).

## Limits

- The post states no architecture numbers beyond the 6.7 billion parameters and the model vocabulary: the layer count, widths, head count and head dimension are not in it, and the configuration file of the released weights carries them.
- It names no learning-rate schedule, batch size, number of training steps or precision of training, and gives no ablation of the architecture or optimization choices; the stability claims are stated of the run, not measured against a baseline.
- The zero-shot comparison of Table 1 is the authors' own, run through their evaluation framework on checkpoints of each model with no prompt tuning.
- The post is a company announcement as much as a report: the quality bar it sets is matching LLaMA-7B, and the finetuned variants are described by their datasets and licenses rather than by evaluation beyond Table 1.