---
type: result
summary: A transformer trained on bursty Omniglot image-label sequences with a large number of rarely occurring classes learns in context on holdout classes, and both data properties are needed together.
rigor: empirical
provenance: published
source: "[[chan2022data]]"
locator: "Section 3.1 and Figures 2 and 3"
assumes: ["[[Bursty Omniglot image-label sequences]]", "[[Bursty training sequences]]", "[[Many rare classes]]", "[[Fixed label for each class across training]]", "[[Transformer on image-label sequences]]", "[[Softmax cross-entropy loss on the query label]]", "[[Four-shot two-way in-context evaluation]]", "[[In-weights evaluation of trained classes]]", "[[Adam]]"]
shows: ["[[In-context learning]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
review: draft
---

Train a [[Transformers|transformer]] on [[Bursty Omniglot image-label sequences]] whose labels are [[Fixed label for each class across training|fixed across training]], varying the proportion of bursty sequences and holding a large number of rarely occurring classes, under the [[Softmax cross-entropy loss on the query label]] and [[Adam]]. Then the model [[In-context learning|learns in context]]: on the [[Four-shot two-way in-context evaluation]] of holdout classes, accuracy rises above chance as the proportion of bursty sequences grows, and as the number of classes grows from 100 to 1600 at a fixed degree of burstiness $0.9$, and further to 12800 by rotating and flipping the images, which the source notes may additionally push the models towards in-context learning through a label-multiplicity effect, since some Omniglot images have rotational or mirror symmetries. The two properties are needed together: the source states that it needs both burstiness and a large number of classes for in-context learning to emerge. The gain in in-context learning comes with a decrease in in-weights learning ([[In-weights evaluation of trained classes]]): greater burstiness and more classes simultaneously lower it, and even controlling for the number of exposures to each class, the model trained with 1600 classes is much slower to reach similar levels of in-weights learning.

```quote
In our first experiments, we vary levels of burstiness in the training data by varying the proportion of bursty vs non-bursty sequences in the training data (as described in Section 2.1). [...] the model displays better in-context learning with more burstiness in training (Fig 2(a)). We also see that in-context learning trades off against in-weights learning – greater burstiness simultaneously leads to lower weight-based learning (Fig 2(b)). [...] Importantly, we need both burstiness and a large number of classes for in-context learning to emerge.
```

## Method

Empirical. [[chan2022data]] train a 12-layer transformer (embedding size 64) on 500k steps with Adam under the schedule of Appendix A of the source (linear warmup to a maximum learning rate of 3e-4 at 4000 steps, then inverse square root decay); the architecture comparison of Section 3.3 varies the maximum learning rate and the number of warmup steps over 15 samples each (Appendix C.1 of the source), on sequences of [[Omniglot]] image-label pairs; the burstiness experiments vary the proportion of bursty sequences, and the class-number experiments fix it at $0.9$ and vary the number of classes from 100 to 1600 and to 12800. Each result is averaged over the runs of the experiment it comes from: 5 runs, except the experiments of Figures 5 and 6, which were run with 3 seeds each (Appendix A of the source); evaluation is 4-shot 2-way on holdout classes for in-context learning and on trained classes for in-weights learning (Section 2.3 of the source).

## Remarks

- The result is an observation on one architecture, one data set and one training budget; it does not say that the same holds for language models or for larger transformers.
- The "both properties needed" claim is the source's own: it states that it needs both burstiness and a large number of classes for in-context learning to emerge (Section 3.1 of [[chan2022data]]). The figures show the effect of each property alone — burstiness alone (Figure 2) and the number of classes alone (Figure 3) — without the source saying in words that either alone leaves in-context learning at chance.
- The trade-off with in-weights learning is the subject of [[In-context and in-weights learning trade off under uniform training but co-exist under skew]], which shows that a skewed class distribution removes it.
- The models can lose an initial bias towards in-context learning over the course of training, moving towards in-weights learning (Section 3.1 of [[chan2022data]]).
