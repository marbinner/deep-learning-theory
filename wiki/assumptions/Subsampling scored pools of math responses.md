---
type: assumption
summary: "Each sample budget is evaluated by drawing candidate sets from a fixed pool of 10,000 scored answers to a given math problem."
axis: [data, regime]
source: "[[yano2026tail]]"
locator: "Section 6, Setting and Figure 3"
review: draft
---

Use a pool of 10,000 responses for each generator and problem. For each budget, draw that many responses from the pool, select by reward score and average accuracy over 1,000 repetitions. The math comparisons in Figure 3 use MATH with Pythia-12B or Llama-3-8B-Instruct and GSM8K with Llama-3-8B-Instruct.

```quote
we sampled $n$ responses from the 10,000 responses, simulated this process 1,000 times, and report the average.
```

## Remarks

The resampling measures variation within the available responses. An answer absent from the pool cannot enter any of these candidate sets.
