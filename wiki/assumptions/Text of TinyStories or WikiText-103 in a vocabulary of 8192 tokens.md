---
type: assumption
summary: "The model is trained to predict the next token of TinyStories or of WikiText-103, cut into 8192 kinds of tokens by byte-pair encoding, and is tested on held-out text of the same corpus."
axis: [data, target]
source: "[[cagnetta2026deriving]]"
locator: "Appendix E, Datasets and tokenization"
uses: ["[[TinyStories]]", "[[WikiText-103]]"]
review: draft
---

The text is either [[TinyStories]] or [[WikiText-103]]. It is cut into tokens by byte-pair encoding with a vocabulary of 8192 tokens, and the documents are joined into one stream with a separator between them. The target is the next token.

```quote
Our experiments use the TinyStories (Ronen and Yuanzhi, 2023) and WikiText (Merity et al., 2017) (wikitext-103-raw-v1) datasets. All text is tokenized using a two-stage procedure consisting of whitespace pre-tokenization followed by byte-pair encoding (BPE) (Gage, 1994; Sennrich et al., 2016) with a vocabulary size of 8192.
```

## Remarks

- The test text is the validation set for TinyStories, and the validation and test sets together for WikiText-103.
