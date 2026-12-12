---
type: paper
title: "Language Models are Unsupervised Multitask Learners"
authors:
  - "Alec Radford"
  - "Jeffrey Wu"
  - "Rewon Child"
  - "David Luan"
  - "Dario Amodei"
  - "Ilya Sutskever"
year: 2019
venue: "OpenAI technical report"
url: https://cdn.openai.com/better-language-models/language_models_are_unsupervised_multitask_learners.pdf
aliases: ["Language Models are Unsupervised Multitask Learners"]
summary: Introduces GPT-2 and the WebText corpus, and reports that a language model trained on WebText performs several tasks zero-shot, with performance improving log-linearly in model size.
review: draft
---

## What it shows

- Builds WebText from the outbound links of Reddit that received at least 3 karma: 45 million links, which after de-duplication and cleaning give slightly over 8 million documents and 40 GB of text, with all Wikipedia documents removed (Section 2.1).
- Trains four Transformer language models of 117M, 345M, 762M and 1542M parameters, the last with 48 layers and a model width of 1600 (Section 2.3, Table 2).
- Modifies the [[GPT-1|OpenAI GPT]] model by moving layer normalization to the input of each sub-block, adding a layer normalization after the final self-attention block, scaling the weights of the residual layers at initialization by the inverse square root of the number of residual layers, expanding the vocabulary to 50,257, raising the context to 1,024 tokens and using a batch size of 512 (Section 2.3).
- Reports that the largest model, GPT-2, reaches state-of-the-art results on 7 of the 8 language-modeling datasets it is tested on in a zero-shot setting, and that performance improves log-linearly with model size across the tasks measured (Abstract, Table 3).
- Reports zero-shot results of 8.63 perplexity and 63.24% accuracy on LAMBADA, 93.30% and 89.05% accuracy on CBT-CN and CBT-NE, 18.34 and 17.48 perplexity on WikiText-2 and WikiText-103, 35.76 and 42.16 on PTB and 1BW, 55 F1 on CoQA, 70.70% on the Winograd Schema Challenge, 4.1% exact match on Natural Questions, and 5 and 11.5 BLEU on WMT-14 English-French and French-English (Sections 3.1–3.8, Table 3).
- Measures the overlap between the test sets of common language-modeling benchmarks and WebText as 8-gram overlap, with an average of 3.2%, and concludes that it gives a small but consistent benefit to the reported results (Section 4, Table 6).
- Reports that the models still underfit WebText, with held-out perplexity still improving given more training time (Section 3).

## Limits

- The report names no optimizer, learning-rate schedule, number of training tokens or number format; it says only that the learning rate of each model was tuned by hand for the best perplexity on a 5% held-out sample of WebText (Section 3).
- WebText has not been publicly released, as the model card of the released weights says, and the report gives its size in bytes and documents rather than in tokens (Section 2.1).
- The zero-shot results are measured with invertible de-tokenizers that remove tokenization artifacts, which the report says is a simple form of domain adaptation (Section 3.1).
- The report is an OpenAI technical report and was not published in a journal or at a conference.
