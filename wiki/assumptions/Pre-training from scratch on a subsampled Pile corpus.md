---
type: assumption
summary: The model is pre-trained from scratch, by next-token prediction with the training configuration the source lists, on a subsampled corpus of the Pile whose contents are varied deliberately in the experiments that cite it.
axis: algorithm
source: "[[jiang2024investigating]]"
locator: "Section 3.1"
review: draft
---

Training is from-scratch pre-training of a language model by next-token prediction on a fixed text corpus, with the training configuration the source lists (Appendix A of the cited paper), and with the corpus under the experimenter's control: the same base corpus is used across conditions and the contamination is added to it or filtered out of it. The statement that cites this says which model and which corpus.

```quote
Following (16), we construct a pre-training corpus by subsampling 1.95M documents from the Pile (9) for a total of 3.3B tokens, which is compute-optimal based on Chinchilla scaling laws (13).
```

## Remarks

- The name quotes the source's own setup; the hyperparameters live in the citing statement's Method section, not here.
