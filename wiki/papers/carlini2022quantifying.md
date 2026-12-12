---
type: paper
title: "Quantifying Memorization Across Neural Language Models"
authors:
  - "Nicholas Carlini"
  - "Daphne Ippolito"
  - "Matthew Jagielski"
  - "Katherine Lee"
  - "Florian Tramèr"
  - "Chiyuan Zhang"
year: 2023
venue: "International Conference on Learning Representations (ICLR), 2023"
arxiv: "2202.07646"
summary: "Defines extractable memorization and reports three log-linear relationships: memorization grows with model size, with the number of times a string is duplicated, and with the number of tokens of context."
review: draft
---

## What it shows

- Defines a string as extractable with `k` tokens of context from a model when the model produces it by greedy decoding after a length-`k` prefix that precedes it in the training data (Section 3.1, Definition 3.1).
- On GPT-Neo models of 125M to 6B parameters trained on the Pile, the fraction of extractable sequences grows log-linearly with model size: a tenfold increase in model size corresponds to an increase of 19 percentage points, with a near-perfect log-linear fit (Section 4.1, Figure 1(a)).
- On the same models, sequences repeated more often in the training set are more likely to be extractable, again log-linearly, from sequences repeated a few times to those repeated hundreds of times (Section 4.2, Figure 1(b)).
- The fraction of extractable sequences grows log-linearly with the number of tokens of context: 33% of the evaluated sequences are extractable from the 6B model at 50 tokens of context and 65% at 450 tokens (Section 4.3, Figure 1(c)).
- Replicates the model-size trend on the T5 family trained on C4 and on the OPT family, and confirms that models trained on deduplicated C4 memorize less, with the exact-deduplicated model memorizing 1.2% of sequences repeated below 35 times against 3.6% without deduplication (Sections 5.1 to 5.3, Figure 4).

## Limits

- The absolute rates come from a sample of about 50,000 sequences per model and from a duplicate-normalized subset, not from the whole training set; the authors say the biased sample over-represents duplicated strings (Section 3.2).
- The duplication trend is not monotone for T5 on C4: sequences repeated about 140 times are more likely to be memorized than sequences repeated 159 to 196 times, which the authors attribute to whitespace-heavy duplicates (Section 5.1).
- The GPT-2 baseline models were trained on a different dataset, WebText, and complete about 6% of the same prompts, against 40% for a comparably sized GPT-Neo model; the authors argue from a qualitative check that the difference is memorization rather than generalization (Section 4.1).
- The paper measures greedy decoding and a prompt drawn from the training data, which upper-bounds what an adversary without the training set can extract (Section 3.1).
