---
type: definition
kind: object
family: dataset
summary: A corpus of about 888 thousand words of English text used for word-level language modelling.
axis: [data, target]
source: "[[bai2019deep]]"
locator: "Appendix F"
review: draft
---

The **Penn Treebank** (PTB) is a corpus of English text used for character- and word-level language modelling. In the word-level version used by [[bai2019deep]] it contains about 888 thousand training words and a vocabulary of 10,000 words, with punctuation and capitalization removed.

```quote
The Penn Treebank (PTB) corpus [31] is a commonly used dataset for character- and word-level language modeling. When used for word-level language modeling, PTB contains about 888K words at training, with a vocabulary size of 10,000.
```

## Remarks

- The corpus is used here as a condition on the data of a language-model experiment; the target is the next word, as in [[autoregressive next-token prediction]].
