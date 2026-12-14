---
type: result
summary: "Pretraining four RoBERTa-base masked language models from scratch, two tokenizations differing only in the tokenization, the unigram-LM tokenization matches or beats BPE on every fine-tuned task, by up to 10% on Japanese TyDi QA."
rigor: empirical
provenance: published
source: "[[bostrom2020byte]]"
locator: "Section 4, Table 4"
assumes: ["[[Masked language modelling]]"]
architectures: ["[[Transformers]]"]
unreported: [target, initialization, regime]
about: ["[[Tokenization]]"]
review: draft
---

Pretrain four [[Transformers|transformer]] masked language models of the RoBERTa-base architecture from scratch, controlling for the data, the objective and the optimization procedure: one pair on English Wikipedia (about 3 billion tokens), one on Japanese Wikipedia (about 0.6 billion tokens), each pair differing only in the tokenization — BPE against the unigram LM method of Kudo (2018), both vocabularies of 20,000 tokens — and fine-tune them on SQuAD, MNLI and CoNLL-2003 NER for English, and the Japanese minimal-answer subset of TyDi QA for Japanese. The unigram LM tokenization matches or outperforms BPE on every task: the largest gap is on Japanese TyDi QA, where it reaches $54.4$ F1 against $42.1$ F1 for BPE; the paper reports the gap in its Japanese QA experiments as an improvement of up to $10\%$. The paper suggests that the higher morphological plausibility of the unigram LM tokenization may translate into better downstream task performance (Section 4), and separately reports that BPE's greedy construction leaves intermediate junk tokens and absorbs frequent affixes, while the unigram LM method selects tokens by a global optimization (Section 3.2).

```quote
We pretrain four transformer masked language models using the architecture and training objective of RoBERTa-base (Liu et al., 2019) using the reference fairseq implementation (Ott et al., 2019). Two are pretrained on the text of English Wikipedia, comprising $\sim$3B tokens under either tokenization. The other two are pretrained on the text of Japanese Wikipedia, comprising $\sim$0.6B tokens. In each pair, one model is pretrained on the BPE tokenization of the corpus, and the other on the unigram LM tokenization, each with a vocabulary of 20,000 tokens.
```

## Method

The four models are pretrained with the architecture and objective of RoBERTa-base with the fairseq implementation, on the text of English or Japanese Wikipedia, about 3B and 0.6B tokens under either tokenization; in each pair one model sees the BPE tokenization and the other the unigram LM tokenization, each with a vocabulary of 20,000 tokens. Each English model is fine-tuned on SQuAD question answering, MNLI textual entailment and the English portion of CoNLL 2003 named-entity recognition; the Japanese models on the Japanese minimal-answer subset of TyDi question answering. Fine-tuning results are averaged over 5 fine-tuning seeds; the source pretrained each model once per tokenization, "due to computational constraints".

## Remarks

- The source pretrained each tokenization once, so the seed variation covers fine-tuning only; the paper notes this in the caption of Table 4.
- The comparison includes BERT-base for reference, but the paper notes that a direct comparison cannot be made because BERT-base uses a larger pretraining corpus and a larger subword vocabulary.
- The finding is for RoBERTa-base on Wikipedia-scale corpora in two languages at one vocabulary size; the paper tests no other architectures, corpora or scales.
- The link between the morphological alignment of [[Unigram-LM tokenization aligns better with morphology than BPE]] and the downstream gaps is the paper's interpretation, not a measurement.