---
type: paper
title: "Fast Transformer Decoding: One Write-Head is All You Need"
authors: [Noam Shazeer]
year: 2019
venue: "arXiv preprint"
arxiv: "1911.02150"
summary: Proposes multi-query attention, in which the query heads of a multi-head attention layer share one set of keys and values, and reports that this speeds incremental decoding with a slight loss of quality.
review: draft
---

## What it shows

- Proposes multi-query attention, a variation of multi-head attention in which the different heads share a single set of keys and values, and gives the code for the batched and incremental forms (Section 3).
- Reports that the ratio of memory access to arithmetic operations of incremental decoding falls by a factor of the number of heads, the term that reloads the keys and values at each step shrinking by that factor, under the paper's simplifying assumptions (Section 3.1).
- Reports on WMT 2014 English-German that a 211-million-parameter multi-query model reaches 26.5 dev BLEU against 26.7 for the 211-million-parameter multi-head baseline at equal parameter count, and a dev log-perplexity of 1.439 against 1.424 (Table 1, Section 4.2).
- Reports that on the same task the decoder of a multi-query model takes 3.9 ms per incremental step against 47 ms for the multi-head baseline, 3.8 versus 46 amortized microseconds per token (Table 2, Section 4.3).
- Reports on the Billion-Word Language Modeling Benchmark that the multi-query model reaches a dev per-word perplexity of 30.2 against 29.9 for the multi-head baseline and 30.9 to 31.2 for the alternatives that decrease the number of heads or the key and value dimension (Table 3, Section 4.2).

> [!notation]
> - $h$ — the number of heads of an attention layer: the number of query heads, which a multi-query layer shares one key head and one value head between.

## Limits

- The quality loss of multi-query attention is measured only at the scale of 211 and 192 million parameters, on one translation task and one language-modeling task, and the paper reports no result at larger scale.
- The paper gives no account of why sharing the keys and values costs quality, and no theory of the trade-off between the key-value dimension and the feed-forward width that the parameter-matched models make.
- The performance analysis holds under simplifying assumptions: the number of query positions equal to the number of key-value positions, the key and value dimensions equal to the input dimension over the number of heads, and the number of positions at most the input dimension. The measured speedups are on TPUv2 with padded fixed shapes, and the paper notes that an implementation of incrementally growing the tensors could save time near the beginning of the sequence.
