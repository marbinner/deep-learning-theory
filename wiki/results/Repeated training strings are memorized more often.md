---
type: result
summary: "In GPT-Neo models trained on the Pile, training strings repeated more often are more likely to be extractable, following a log-linear trend from a few repetitions to hundreds."
rigor: empirical
provenance: published
source: "[[carlini2022quantifying]]"
locator: "Section 4.2, Figure 1(b)"
assumes: ["[[The Pile]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
unreported: [algorithm, initialization]
shows: ["[[Memorization of training data]]"]
architectures: ["[[Transformers]]"]
review: draft
---

For the GPT-Neo models trained on [[The Pile]], the fraction of training sequences that are [[Extractable memorization of a training sequence|extractable]] increases with the number of times the sequence occurs in the training data. The increase is log-linear over buckets of sequences repeated between 2 and about 900 times, each bucket holding 1,000 distinct sequences: models rarely reproduce strings repeated only a few times, and the probability rises steeply for highly duplicated strings. The trend is measured with the same prompts and the same 50-token continuation test at every duplication count.

```quote
Figure 1(b) shows our results, aggregated over all sequence lengths. We observe a clear log-linear trend in memorization. While models rarely regurgitate strings that are repeated only a few times, this probability increases severely for highly duplicated strings.
```

## Method

The evaluation set is the duplicate-normalized sample of Section 3.2: for each sequence length from 50 to 500 tokens and each bucket of duplication counts, 1,000 sequences are drawn from the Pile, with buckets from 2 to about 900 repetitions. A sequence is counted as extractable when the model, prompted with all but its last 50 tokens, emits those 50 tokens exactly under greedy decoding. The fraction is averaged over all sequence lengths and plotted against the duplication count on a logarithmic axis (Figure 1(b)).

## Remarks

- The paper reports that memorization still happens with just a few duplicates, so deduplication reduces but does not eliminate leakage (Section 4.2).
- The trend is not monotone for the T5 models trained on C4: sequences repeated about 140 times are more likely to be memorized than sequences repeated 159 to 196 times, which the authors attribute to whitespace-heavy duplicates (Section 5.1).
- The source does not report the initialization of the models.
