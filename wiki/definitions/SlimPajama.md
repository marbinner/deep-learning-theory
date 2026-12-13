---
type: definition
kind: object
family: dataset
summary: "A cleaned and globally deduplicated version of RedPajama: 627 billion tokens of text and code from seven sources, reduced from 1.2 trillion tokens."
axis: data
source: "[[shen2023slimpajama]]"
locator: "Abstract; Sections 2.3 and 6.1; Tables 2 and 8"
built-from: "[[RedPajama]]"
modality: [text, code]
task: "Language model pretraining: the documents of the corpus are the inputs, and the paper trains autoregressive decoder-only models on 330-billion-token subsets of it (Sections 2.1 and 4.1; Table 3)."
examples:
classes:
input-size: "Documents of plain text and source code of varying length, with no fixed size; documents of fewer than 200 characters are filtered out in every source except Books and GitHub, and the paper reports the size of the corpus in tokens, not the size of one document (Section 2.3.1; Tables 2 and 8)."
synthetic: no
review: draft
---

**SlimPajama** is a corpus of text and source code for pretraining language models: the 1.2-trillion-token [[RedPajama]] corpus, filtered and globally deduplicated to 627 billion tokens, which the paper reports as the removal of 49.6% of its bytes ([[shen2023slimpajama]], Abstract; Sections 2.3.1, 2.3.2 and 6.1; Table 2). Documents are cleaned of punctuation, consecutive spaces, newlines, tabs and leading or trailing escape characters, and those left with fewer than 200 characters are removed, except in the books and GitHub sources; this step removes 1.86% of the documents (Section 2.3.1, Table 2). Duplicates are removed within and between the sources with MinHashLSH, at a Jaccard similarity threshold of 0.8, over document signatures of preprocessed lowercased 13-grams (Section 2.3.2). The corpus keeps the seven sources of RedPajama: Common Crawl, C4, GitHub, books, arXiv, Wikipedia and Stack Exchange, and Table 8 gives 333, 170, 33, 27, 29, 24 and 21 billion tokens for them, which sum to 637 billion, although the abstract and Section 2.1 give the total as 627 billion. It includes a validation set and a test set of 500 million tokens each, cleaned to remove any overlap with the training data (Section 2.1).

```quote
SlimPajama is a rigorously deduplicated, multi-source dataset, which has been refined and further deduplicated to 627B tokens from the extensive 1.2T token RedPajama dataset contributed by Together. [...] SlimPajama is constructed by filtering low-length documents and applying MinHashLSH deduplication to the 1.2T token RedPajama dataset to reduce it to 627B tokens.
```

## Remarks

- The paper gives the total twice and differently: the abstract, Section 2.1 and Section 6.1 say 627 billion tokens, while the total rows of Table 1 and Table 8 say 637 billion, and the per-source counts of Table 8 sum to 637 billion. The entry reports 627 billion, as the abstract and Section 2.1 do, and gives Table 8's per-source counts as the table gives them.
- The paper reports no number of documents for the corpus, only token counts and the proportion of documents that the low-length filter removes, so `examples` is empty.
- The paper describes an adapted GPT-NeoX BPE tokenizer with a vocabulary of 50,277, and counts its 330-billion-token training sets after tokenization with it (Section 4.2); it does not say which tokenizer produced the corpus counts of the abstract and of Tables 1 and 8.
- The corpus includes source code from GitHub, 5.2% of the tokens in Table 8, so `modality` names code as well as text.
- The paper trains its models on 330-billion-token subsets of the corpus, not on all of it, and resamples some sources for more than one epoch (Section 2.1); the entry's `task` describes the pretraining those runs perform.
- The dataset family has no property for the number of tokens, so the token counts stand in the statement above and not in the front matter.
