---
type: result
summary: In an encoder trained on five-digit addition, almost every failure on twenty-digit sums has at least three carries in total and, separately, at least two consecutive carries; larger values of either change accuracy no further.
rigor: empirical
provenance: published
source: "[[jelassi2023length]]"
locator: "Section 6.2, Figure 6"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Decimal addition task]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
review: draft
---

An encoder-only universal transformer trained on pairs of five-digit integers and evaluated on sums of twenty digits fails almost exactly where the carry chain is long enough to matter: of the failures at 20 digits, almost all happen on additions with at least three carries in total, and separately on additions with at least two consecutive carries, and larger values of either count have no further impact on the accuracy (Section 6.2, Figure 6(a) and (b) of [[jelassi2023length]]). The paper introduces the two counts as the total number of carries and the maximum number of consecutive carries in the sum. When the model is wrong it is usually wrong on only a few digits, and the wrong digits concentrate on the first and second positions, the largest powers of ten in the sum.

```quote
First, we assess the role of carries, by introducing two metrics: the total number of carries (NC), and the maximum number of consecutive carries (MC). As Figures 6(a) and 6(b) indicate, almost all model failures happen on additions involving at least three carries, and two consecutive carries. Larger values of MC and NC have no further impact. [...] when wrong, the model usually does not hallucinate a irrelevant answer (with many wrong digits), but fails on just a few. Errors also concentrate on the first and second positions: the largest powers of ten in the sum.
```

## Method

The model is a standard universal transformer with 6 layers, 1024 model dimensions and 16 attention heads, an encoder-only transformer with shared layers and a linear classifier over the output positions, trained with cross-entropy on each output position on 5000 examples of one to five digits (Section 2 of [[jelassi2023length]]); the paper's default test set is 10,000 freshly drawn pairs per step, and the addition results of Table 1 are reported on 100,000-example test sets averaged over 3 seeds (Section 3). The counts are computed on the addition itself: the total number of carries in the sum, and the longest run of consecutive positions at which a carry is produced. The Figure 6 caption reports 57% accuracy on 20-digit additions for the standard UTransformer configuration of that figure (depth 6, model dimension 1024, 16 heads) and does not say which position embedding it uses; the paper's Section 3 reports 21.3% for its best relative-embedding model at 20 digits (Table 1), a number the two belong to different configurations of the paper.

## Remarks

- The source measures the two counts on the instances and relates them to the accuracy of one trained model; it does not vary the carry-chain length in the training distribution, so the result is a diagnosis of where the failures are, not a statement about what the training data would need to contain.
- The task here is addition with padding to fixed length with a special padding token, which the paper says is crucial for the model to deal with carries; the paper never states the digit order of the operands (Section 2). The paper reports that all models reach 100% in-domain accuracy (Section 3), that is, on sums of the digit count they were trained on (Section 2).
- The paper's other addition finding is about the position encoding rather than the carry: models with absolute position embeddings do not extrapolate, and its test on element-wise addition — addition without carries — rules out carry propagation as the reason relative encodings do (Section 6.1).
- The paper reports the objective, the optimizer and the initialization: cross-entropy on each output position (Section 2.2), AdamW with a cosine schedule, batch size 32 and a learning rate between $10^{-5}$ and $10^{-4}$ (Section 2.2), and random Gaussian values for the other parameters (Section 2.2). None of the three is recorded as a condition because the wiki has no assumption note for this training procedure; the objective is stated in the Method above, and the initialization and the algorithm are left out as gaps rather than recorded wrongly or listed as unreported, which would say the source does not report them when it does.