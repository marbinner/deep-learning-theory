---
type: result
summary: "Against gold morpheme boundaries, the unigram-LM tokenization of subwords aligns better with morphology than BPE: F1 30.3% against 19.3% on English and 77.2% against 73.8% on Japanese."
rigor: empirical
provenance: published
source: "[[bostrom2020byte]]"
locator: "Section 3.1, Table 3"
architectures: ["[[Transformers]]"]
unreported: [target, initialization, algorithm, regime]
about: ["[[Tokenization]]"]
review: draft
---

Segment the words of English and Japanese Wikipedia with the two tokenizations — BPE, and the unigram LM method of Kudo (2018), which decodes the segmentation of maximum likelihood under a unigram language model — and compare the subword boundaries with morphological references (the source states no vocabulary size for this comparison). The unigram LM tokenization aligns with morphology better in both languages: against the gold surface allomorph boundaries of CELEX2, its F1 on English words of two or more morphemes is $30.3\%$, against $19.3\%$ for BPE; against the reference tokenizations of MeCab with the UniDic dictionary, its F1 on Japanese is $77.2\%$, against $73.8\%$ for BPE. The unigram LM method recovers common affixes such as `-ly`, `-s`, `pre-` and `tri-` that BPE absorbs into adjacent units.

```quote
We find that for both languages, the segmentations produced by the unigram LM method correspond more closely to the morphological references, confirming our qualitative analysis. On English data, both unsupervised methods exhibit low boundary recall; we attribute this to the fact that they represent many common words with underlying derivational morphology as single tokens, although for BPE this is compounded by effects we discuss in Section 3.2.
```

## Method

The source segments the text of English and Japanese Wikipedia with BPE and with the unigram LM method; it does not state the vocabulary size used for this comparison, which it states (20,000 tokens) only for the pretraining experiments of Section 4. For English it produces gold surface allomorph boundaries from the CELEX2 lexical database and compares the subword boundaries of words with two or more morphemes, weighted by their frequency in English Wikipedia; for Japanese it compares the tokenizations with the morphological references produced by the MeCab tool with version 2.3.0 of the UniDic dictionary. The comparison is precision, recall and F1 of the subword boundaries against the references (Table 3 of the source).

## Remarks

- The comparison measures agreement with reference segmentations, not the effect of that agreement on task performance; the link between the two is the paper's interpretation (Section 3.2).
- Both unsupervised methods show low boundary recall on English, which the paper attributes to common words with derivational morphology being represented as single tokens.
- The finding is about the two tokenization algorithms on these two corpora at this vocabulary size; the paper tests no other languages, corpora or vocabulary sizes.