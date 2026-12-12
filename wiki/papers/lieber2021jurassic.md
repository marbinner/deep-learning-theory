---
type: paper
title: "Jurassic-1: Technical Details and Evaluation"
authors: [Opher Lieber, Or Sharir, Barak Lenz, Yoav Shoham]
year: 2021
venue: "AI21 Labs (white paper)"
url: https://uploads-ssl.webflow.com/60fd4503684b466578c0d307/61138924626a6981ee09caf6_jurassic_tech_paper.pdf
aliases: [Jurassic-1 white paper]
summary: "AI21 Labs' white paper on Jurassic-1: the architecture, tokenizer and training of J1-Jumbo (178B) and J1-Large (7.5B), and their evaluation against GPT-3."
review: draft
---

The white paper is published by AI21 Labs on its own site as a PDF and is not on arXiv; the `url` above is the address of the PDF that the announcement of Jurassic-1 links. The tool does not read a PDF, so the passage quoted in the wiki was copied from the PDF by hand.

## What it shows

- Introduces Jurassic-1 as a pair of auto-regressive language models released by AI21 Labs, J1-Jumbo with 178 billion parameters and J1-Large with 7.5 billion (Table 1), inspired by GPT-3 (Abstract, Section 1).
- Gives the architecture of both models in Table 1: J1-Jumbo has 76 layers, a hidden dimension of 13,824, 96 attention heads of dimension 144 and a 256K vocabulary; J1-Large has 32 layers, a hidden dimension of 4,096, 32 attention heads of dimension 128 and the same 256K vocabulary.
- Says that the models are based on the decoder module of the Transformer architecture of Vaswani et al. (2017) with the modifications of Radford et al. (2019), and that J1-Jumbo's 76 layers were chosen from a theory of the depth-to-width tradeoff that puts the best depth near 80 layers at a parameter budget of 175 billion not including the embedding matrix (Section 2.1).
- Describes a SentencePiece tokenizer with a budget of 256K vocabulary items, not restricted to word boundaries, whose vocabulary mixes word pieces, whole words and multi-word expressions; it measures 0.163 tokens per byte on English text against 0.227 for GPT-3's BPE tokenizer (Section 2.2, Table 2).
- Reports that the models were trained with the conventional auto-regressive objective on 300 billion tokens from publicly available resources, with base learning rates of 1.2e-4 and 0.6e-4 and batch sizes of 2M and 3.2M tokens for J1-Large and J1-Jumbo, a linear warm-up over roughly the first 375 million tokens, and a batch size raised from 32K tokens (Section 2.3).
- Evaluates the models by average log-probability per byte on corpora from the Pile, zero-shot on a select set of tasks from Brown et al. (2020), and few-shot on the DBPedia-14 and TREC-6 text-classification tasks, finding them on par with their GPT-3 counterparts in zero-shot and better in few-shot where more examples fit in the prompt (Sections 3, Tables 4 and 6, Figure 2).
- Reports a bias evaluation on StereoSet, finding the models marginally less biased than their GPT-3 counterparts on that benchmark (Section 3, Table 7).

## Limits

The paper is a white paper by the developer and is not peer reviewed. It gives no feed-forward width, activation function, normalization, positional encoding, optimizer by name, decay schedule after the warm-up or tied-embedding choice, and no licence for the weights; it mentions half-precision only for the memory needed to store the parameters (Section 2.3), not a format used in training. It states the maximal sequence length of 2,048 tokens only in passing, and gives the vocabulary as `256K`. It publishes no configuration file; AI21 made the models available through the AI21 Studio API and published no weights.
