---
type: result
summary: "On MATH, at a fixed generation budget there is an optimal ratio of sequential revisions to parallel samples, and the optimal ratio depends on difficulty: easy problems favor sequential revisions while harder problems favor a balance."
rigor: empirical
provenance: published
source: "[[snell2024scaling]]"
locator: "Section 6.2, Figure 7"
assumes: ["[[Pass-fail problems]]", "[[Problems from the MATH test split]]", "[[Sequential revisions of a language model]]", "[[Repeated sampling from a language model]]", "[[Fixed comparison budget of sequential revisions and parallel samples]]"]
uses: ["[[Test-time compute allocation]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]", "[[Depth versus breadth of reasoning]]"]
review: draft
---

On the 500 test problems of MATH with the PaLM 2-S* revision model, when a fixed generation budget is split between [[Sequential revisions of a language model|sequential revisions]] and [[Repeated sampling from a language model|parallel samples]], there is a ratio that achieves the maximum accuracy with verifier selection. The best ratio depends on the problem's difficulty: easy problems attain their best accuracy when all of the budget goes to sequential revisions, while on difficult problems the best result balances sequential and parallel computation. The paper reports largely similar trends with majority selection in its Appendix B, although there the easier questions are mostly invariant to the sequential-to-parallel ratio while harder questions still have an ideal ratio.

```quote
Trading off sequential and parallel test-time compute. To understand how to optimally allocate sequential and parallel compute, we perform a sweep over a number of different ratios. We see, in Figure 7 (left), that indeed, at a given generation budget, there exists an ideal sequential to parallel ratio, that achieves the maximum accuracy. We also see in Figure 7 (right) that the ideal ratio of sequential to parallel varies depending on a given question’s difficulty. In particular, easy questions benefit more from sequential revisions, whereas on difficult questions it is optimal to strike a balance between sequential and parallel computation. This finding supports the hypothesis that sequential revisions (i.e., varying the proposal distribution) and parallel sampling (i.e., search with verifiers) are two complementary axes for scaling up test-time compute, which may be more effective on a per-prompt basis.
```

## Method

For each fixed generation budget the paper sweeps the fraction of the budget given to sequential revisions versus parallel samples, with the verifier selecting the best answer across the chains (Figure 7, left). For the difficulty breakdown it uses a generation budget of 128 and groups test questions into five difficulty bins by their oracle pass@1 rate, estimated from 2048 samples (Figure 7, right; Section 3.2). In the predicted version the true pass@1 is replaced by the process reward model's average score over those samples (Section 3.2). The cost of estimating difficulty from 2048 samples is not counted in the reported budgets, and the paper says this is a limitation (Section 3.2).

## Remarks

- The paper frames the two strategies as complementary axes, suggesting that parallel samples may act as a global search over different approaches while sequential revisions may work as local refinement (Section 6.2).
- The result is measured on one model and one benchmark, with a difficulty bin that comes from 2048 samples per problem or from a verifier's scores on them.
- The optimal ratio is not a universal constant; it is reported per budget and per difficulty bin, and the paper leaves a cheap way to estimate difficulty to future work (Section 3.2, Appendix C).
