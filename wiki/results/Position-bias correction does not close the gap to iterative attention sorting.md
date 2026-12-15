---
type: result
summary: Correcting an estimated position-bias curve does not let single-pass attention sorting match iterative sorting on SynthWiki@28K.
rigor: empirical
provenance: published
source: "[[tang2026position]]"
locator: "Abstract and Section 4.2, Tables 1 and 2"
assumes: ["[[SynthWiki long-context extractive question answering]]"]
unreported: [objective, initialization, algorithm]
about: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[SynthWiki long-context extractive question answering]] at about 28,000 tokens, debiasing the attention scores of a single-pass attention sort by an estimated per-prompt position-bias curve gives 94.83% containment accuracy on LLaMA-2-7B-32K-Instruct, identical to uncalibrated one-pass sorting across all 600 examples, while five-pass iterative sorting reaches 95.50%, a difference of 0.67 points within one seed standard deviation. On YaRN-Llama-2-7b-64k, which shows severe recency bias, debiased one-pass sorting reaches 55.83% against 47.17% for uncalibrated one-pass sorting, an improvement of 8.67 percentage points, but remains 14.84 points behind five-pass iterative sorting at 70.67%, closing 37% of the gap. The authors conclude that position-bias correction alone is insufficient to match iterative sorting and that their experiments refute the hypothesis that position bias is the primary bottleneck in this setting.

```quote
We hypothesize that position bias is the primary bottleneck and propose Debiased One-Pass Attention Sorting, which estimates a per-prompt position-bias curve from the low-attention majority of documents and uses it to correct raw attention scores (via subtraction or division) to enable single-pass sorting. Our experiments on two models refute this hypothesis in the tested setting: on LLaMA-2-7B-32K-Instruct, debiasing produces identical results to uncalibrated single-pass sorting (94.83% containment accuracy), while on YaRN-Llama-2-7b-64k, debiasing improves accuracy by 8.67 percentage points but remains 14.84pp behind iterative sorting, closing only 37% of the gap. These results suggest that position-bias correction is insufficient to match iterative sorting, and that repeated reordering provides additional benefits beyond bias correction.
```

## Method

The benchmark contains synthetic long-context extractive question answering instances with one gold document among many distractors, each context about 28,000 tokens. The two models are LLaMA-2-7B-32K-Instruct and YaRN-Llama-2-7b-64k. The comparison includes no sorting, uncalibrated attention sort with one pass, debiased one-pass attention sort, and iterative attention sort with five sort-and-generate passes. The debiased method estimates the bias curve from the low-attention majority of documents, after trimming the top fraction $\alpha$ by attention and binning the rest, then subtracts or divides the attention scores by the estimated curve. Evaluation uses greedy decoding and normalized substring-match accuracy over 200 examples per seed for seeds 42, 123 and 456. Hyperparameters were selected per model on the evaluation set used for the results.

> [!notation]
> - $\alpha$ — the top fraction of documents by attention that is trimmed before estimating the position-bias curve.

## Remarks

This result speaks against the conjecture's picture in this setting: position-bias correction improves one model but does not recover the benefit of iterative sorting, and on the other model has no effect. It does not refute the conjecture as stated, because the conjecture concerns the production of the lost-in-the-middle effect on multi-document question answering by relevance competition in attention, whereas this experiment measures whether correcting an estimated position-bias curve lets single-pass attention sorting match iterative sorting on a synthetic retrieval benchmark. The paper does not identify which additional mechanisms account for the remaining gap, noting this for future work.
