---
type: result
summary: Adding the evaluation data of four benchmarks to the pre-training corpus of GPT-2-small raises its scores, but adding it 10 to 20 times instead of once makes performance fall back, sometimes below the level of the clean corpus.
rigor: empirical
provenance: published
source: "[[jiang2024investigating]]"
locator: "Section 4.2, Figure 1"
assumes: ["[[Evaluation datasets of released benchmarks]]", "[[Pre-training from scratch on a subsampled Pile corpus]]"]
unreported: [target, regime]
architectures: ["[[Transformers]]"]
shows: ["[[Benchmark contamination]]"]
review: draft
---

GPT-2-small models were pre-trained from scratch on the same subsampled Pile corpus with the evaluation data of SST-2, MMLU and SQuAD added once to twenty times (the contamination factor), each configuration measured on the benchmark. On these three datasets performance rises with the factor up to about 10 repetitions and then falls; at 20 repetitions the score in some cases drops below the level of the model pre-trained on the clean corpus. On CNN/DailyMail the ROUGE scores rise steadily with the factor while the UniEval scores follow the same rise-then-fall shape, which the paper reads as a U-shaped general trend; the paper notes the shape may not hold for all datasets and corpora, and reports on AG News a case where contamination does not significantly enhance performance at all.

```quote
For SST-2, MMLU, and SQuAD datasets, we observed a distinct U-shaped performance trend in response to increasing contamination factors. Specifically, as the contamination factor increased, performance initially improved but started to decline when the factor reached around 10 repetitions. Notably, at 20 repetitions, performance in some instances dropped below the baseline level observed when there was no contamination.
```

## Method

The contamination factor is the number of times the evaluation data appear in the pre-training corpus, from 0 to 20 (Figure 1 of the source). Each GPT-2-small model is pre-trained from scratch on the subsampled Pile corpus of 3.3B tokens with the evaluation samples injected at that factor, and evaluated on the benchmark with the protocols of the paper; the contamination is either text-only or text with prompt and ground truth. The result is reported in Figure 1 of the source, not in a table.

## Remarks

- The finding comes from a figure of the source, which has no single passage stating it in words; the quote above is the paper's own summary of the figure in its text.
- The paper says the threshold of repetitions may relate to the model and corpus size and needs more investigation, and that the U-shape "may not universally hold for all datasets and corpora" (Section 4.2, Appendix C).
