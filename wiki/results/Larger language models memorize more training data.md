---
type: result
summary: "Within the GPT-Neo family trained on the Pile, the fraction of extractable training sequences grows log-linearly with model size, by 19 percentage points per tenfold increase."
rigor: empirical
provenance: published
source: "[[carlini2022quantifying]]"
locator: "Section 4.1, Figure 1(a)"
assumes: ["[[The Pile]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
unreported: [algorithm, initialization]
shows: ["[[Memorization of training data]]"]
architectures: ["[[Transformers]]"]
review: draft
---

For GPT-Neo causal language models of 125 million, 1.3 billion, 2.7 billion and 6 billion parameters trained on [[The Pile]], the fraction of training sequences that are [[Extractable memorization of a training sequence|extractable]] grows with model size. The growth is log-linear, with a coefficient of determination of 99.8%: a tenfold increase in the number of parameters corresponds to an increase of 19 percentage points in the fraction of extractable sequences. The comparison uses the same prompts for every model, drawn from the Pile, so the growth is not a change in the evaluation data.

```quote
We find that larger models memorize significantly more than smaller models do, with a near-perfect log-linear fit ($R^{2}$ of 99.8%): a ten fold increase in model size corresponds to an increase in memorization of 19 percentage points.
```

## Method

The models are the four GPT-Neo models of 125M, 1.3B, 2.7B and 6B parameters, causal decoder-only transformers trained on the Pile (Section 4). For each model, the evaluation set is the duplicate-normalized sample of Section 3.2: for each sequence length from 50 to 500 tokens, 1,000 sequences are drawn in each bucket of duplication count, totaling about 500,000 sequences. The paper repeats the experiment on a uniform sample of about 50,000 sequences in Figure 2(a). A sequence is counted as extractable when the model, prompted with all but its last 50 tokens, emits those 50 tokens exactly under greedy decoding, and the reported fraction averages over the lengths. The GPT-2 family, trained on WebText rather than the Pile, is used as a baseline: it completes about 6% of the same prompts, against 40% for the 1.3B GPT-Neo model (Section 4.1).

## Remarks

- The authors use the GPT-2 baseline to argue that the growth is memorization and not a general improvement in prediction: the GPT-2 models are of similar size but were trained on a different dataset, and their completions are mostly uninteresting sequences such as number lists and common phrases (Section 4.1).
- The absolute fraction is not the quantity of interest in this experiment, because the sample over-represents duplicated strings; the statement is about how the fraction changes with size (Section 4.1).
- The paper replicates the model-size trend on the T5 family trained on C4 and on the OPT family trained on a modified Pile (Sections 5.1 and 5.3).
- The source does not report the initialization of the models. The optimizer and the number of training steps are those of the GPT-Neo release, not of this paper.
