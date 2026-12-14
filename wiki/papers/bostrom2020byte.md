---
type: paper
title: "Byte Pair Encoding is Suboptimal for Language Model Pretraining"
authors: ["Kaj Bostrom", "Greg Durrett"]
year: 2020
venue: "Findings of the Association for Computational Linguistics: EMNLP 2020"
arxiv: "2004.03720"
doi: "10.18653/v1/2020.findings-emnlp.414"
summary: "Compares BPE with unigram language-model tokenization for pretraining masked language models: the unigram-LM tokenization aligns better with morphology and matches or outperforms BPE on downstream tasks in English and Japanese."
review: draft
---

## What it shows

- Reports that the unigram LM tokenization of Kudo (2018), which decodes the segmentation of maximum likelihood under a unigram language model, produces subword units that align with morphology much better than BPE: against gold morpheme boundaries from CELEX2, its F1 on English is $30.3\%$ against $19.3\%$ for BPE, and on Japanese against MeCab references $77.2\%$ against $73.8\%$ (Table 3).
- Pretrains four RoBERTa-base masked language models from scratch, one pair on English Wikipedia and one on Japanese Wikipedia, each pair differing only in the tokenization (BPE vs unigram LM, both vocabularies of 20,000 tokens), and fine-tunes them on SQuAD, MNLI, CoNLL-2003 NER and the Japanese minimal-answer subset of TyDi QA (each model pretrained once per tokenization): the unigram LM tokenization matches or outperforms BPE on every task, with the largest gap on Japanese TyDi QA ($54.4$ vs $42.1$ F1; the paper reports an improvement of up to 10% in its Japanese QA experiments) (Table 4, Section 4).
- Suggests that the higher morphological plausibility of the unigram LM tokenization may translate into better downstream task performance (Section 4), and separately reports that BPE's greedy construction leaves intermediate "junk" tokens and absorbs frequent affixes into larger units, while the unigram LM method optimizes the vocabulary globally and avoids both (Section 3.2).

## Limits

- The fine-tuning comparison pretrains each model once per tokenization ("due to computational constraints we did not pretrain more than once per tokenization", Table 4), so the seed variation covers fine-tuning only.
- The downstream results are for RoBERTa-base on Wikipedia-scale corpora in two languages; the paper does not test other architectures, corpora or scales.
- The morphology comparison measures agreement with reference segmentations, not the effect of that agreement on task performance; the link between the two is the paper's interpretation.