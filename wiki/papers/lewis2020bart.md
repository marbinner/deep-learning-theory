---
type: paper
title: "BART: Denoising Sequence-to-Sequence Pre-training for Natural Language Generation, Translation, and Comprehension"
authors: [Mike Lewis, Yinhan Liu, Naman Goyal, Marjan Ghazvininejad, Abdelrahman Mohamed, Omer Levy, Veselin Stoyanov, Luke Zettlemoyer]
year: 2020
venue: "Proceedings of the 58th Annual Meeting of the Association for Computational Linguistics, 7871–7880"
arxiv: "1910.13461"
doi: 10.18653/v1/2020.acl-main.703
summary: Pre-trains a sequence-to-sequence transformer as a denoising autoencoder that reconstructs a document from a corrupted copy of it, and reports state-of-the-art summarization and dialogue results.
review: draft
---

## What it shows

- Introduces BART, a denoising autoencoder for pre-training sequence-to-sequence models: a bidirectional encoder reads a corrupted document and a left-to-right autoregressive decoder reconstructs the original, and the pre-training objective is the negative log likelihood of the original document (Section 2).
- The model is the standard sequence-to-sequence transformer of Vaswani et al. (2017), with the rectified linear activation replaced by GeLU and the parameters initialized from a normal distribution of standard deviation 0.02; the base model has 6 layers in each of the encoder and the decoder and the large model 12 in each, and BART has roughly 10% more parameters than the equally sized BERT (Section 2.1).
- Pre-training corrupts documents with any noising function; the paper compares token masking, token deletion, text infilling, sentence permutation and document rotation, reports the best performance for text infilling together with sentence permutation, and finds that the BART models with text infilling perform most consistently across the tasks of Table 1 (Sections 2.2 and 4.3).
- The large model is pre-trained with 12 layers in each of the encoder and the decoder and a hidden size of 1024, for 500,000 steps with a batch size of 8000, on 160 GB of news, books, stories and web text, with 30% of the tokens masked and all sentences permuted, using the byte-pair encoding of GPT-2 (Section 5.1).
- BART matches RoBERTa with comparable training resources on GLUE and SQuAD and reports gains over previous work on CNN/DailyMail, XSum, ConvAI2 and ELI5; the gain on XSum is up to 6 ROUGE points in the arXiv version (Sections 5.2 and 5.3, Tables 2–5 there) and roughly 3.5 points in the published version (Section 5.3).
- A BART model stacked on a new 6-layer source encoder improves a strong back-translation baseline on WMT16 Romanian–English by 1.1 BLEU, using target-language pre-training only (Section 5.4, and Table 6 of the arXiv version).

## Limits

The paper is a system and empirical paper: it reports the results of the pre-training objectives and of the fine-tuned models on the tasks it lists, and its comparison of objectives holds for the base-size models, the same data and the same fine-tuning procedure (Table 1). It reports that it made minor changes to the learning rate and to the use of layer normalization for each objective, and that these were tuned separately. It names no optimizer, no learning-rate schedule, no number format and no parameter count for the released model, and it does not describe the positional embeddings beyond listing them among the parameters that training updates. The model card and the configuration file of the released weights, [[huggingface2022bartcard]], give the licence and the numbers of the architecture, and neither gives a parameter count or a date for the release.
