---
type: result
summary: On eight synthetic sequence tasks, the best of four transformers trained at the number of layers and heads that the RASP program compiles to reaches 95.99% to 100% test accuracy.
rigor: empirical
provenance: published
source: "[[weiss2021thinking]]"
locator: "Section 5, Table 1"
assumes: ["[[Algorithmic reasoning tasks]]", "[[Cross-entropy loss]]", "[[Adam]]"]
uses: ["[[Compilation of a RASP program to a transformer]]", "[[RASP (definition)]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[RASP]]"]
review: draft
---

Write a [[RASP (definition)|RASP]] program for a synthetic sequence task, compile it with [[Compilation of a RASP program to a transformer|the compilation procedure]] to $L$ layers and $h$ heads, and train transformers of that size on the task. On each of eight tasks — reverse, histogram with and without a beginning-of-sequence token, double histogram, sort, most-frequent tokens, and Dyck-1 and Dyck-2 prefix classification — the best of four trained transformers reaches a test accuracy between 95.99% and 100% (Table 1 of [[weiss2021thinking]]). The paper reads this as evidence that the number of layers and heads its programs compile to is sufficient to solve the tasks.

```quote
We report the accuracy of the best trained transformer for each task in Table 1. Most of these transformers reached accuracies of $99.5\%$ and over, suggesting that the upper bounds obtained by our programs are indeed sufficient for solving these tasks in transformers.
```

## Method

Each task is a sequence-to-sequence problem over a finite alphabet. The transformers are trained with embedding dimension 256 and feed-forward dimension 512 for 100 epochs, with the Adam optimiser, no dropout, and learning rates 0.0003 and 0.0001 with decay 0.98 and 0.99; four transformers are trained for each task and the best test accuracy is reported. Training, validation and test sets have 50,000, 1,000 and 1,000 sequences, and each transformer is trained on sequences of length 0 to 100. Inputs are sampled uniformly from the alphabet and length, except for the Dyck tasks, whose sequences are generated with a bias towards legal prefixes. Excluding the beginning-of-sequence token, the alphabet has 3 tokens for Dyck-1, 5 for Dyck-2, 100 for reverse and sort, and 26 for the other tasks (Appendix A.2). The task list and the layer and head counts are in Table 1: 2 layers and 1 head for reverse, 1 layer and 1 or 2 heads for the histograms, 2 layers and 2 heads for double histogram, 2 layers and 1 head for sort, 3 layers and 2 heads for most-frequent tokens, 2 layers and 1 head for Dyck-1, and 3 layers and 1 head for Dyck-2. The best test accuracies are 99.99% for reverse, 100% for histogram with a beginning-of-sequence token, 99.97% for histogram without one, 99.58% for double histogram, 99.96% for sort, 95.99% for most-frequent tokens, 99.67% for Dyck-1 and 99.85% for Dyck-2.

## Remarks

- The accuracy is the best of four runs, not an average. The paper reports that for five of the eight tasks the attention patterns of the trained transformer match the compiled ones at least partly, and for sort, most-frequent tokens and Dyck-2 they do not (Table 1).
- The source names the standard cross-entropy loss on the target output in the caption of Figure 1 and the standard output loss in Appendix A.2; the attention-regularised models add an MSE term to that standard loss, and the two experiments of Section 5 use it alone.
- The bound is on the number of layers and heads, not on the embedding dimension or on the width of the feed-forward sublayers, which the paper fixes at 256 and 512 and does not vary in this experiment.
- The Dyck-2 result uses an addition to RASP, a `select_best` operation, that the paper says the optimal solution needs and that is not part of the language as defined; it is the only task in the table whose program uses it (Table 1, footnote 8).
- The source does not report the initialization, so it is listed as unreported.
