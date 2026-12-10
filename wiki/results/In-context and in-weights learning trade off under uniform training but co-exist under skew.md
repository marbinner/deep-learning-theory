---
type: result
summary: Under a uniform marginal over classes, in-context learning and in-weights learning trade off; a skewed Zipfian marginal lets both co-exist, with a sweet spot at exponent 1.
rigor: empirical
provenance: published
source: "[[chan2022data]]"
locator: "Sections 3.1, 3.2 and 4 and Figures 2, 3 and 6"
assumes: ["[[Bursty Omniglot image-label sequences]]", "[[Bursty training sequences]]", "[[Many rare classes]]", "[[Fixed label for each class across training]]", "[[Transformer on image-label sequences]]", "[[Softmax cross-entropy loss on the query label]]", "[[Four-shot two-way in-context evaluation]]", "[[In-weights evaluation of trained classes]]", "[[Adam]]"]
shows: ["[[In-context learning]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
review: draft
---

Train a [[Transformers|transformer]] on [[Bursty Omniglot image-label sequences]] with a [[Fixed label for each class across training|fixed label per class]], under the [[Softmax cross-entropy loss on the query label]] and [[Adam]]. If the marginal distribution over classes is uniform, in-context learning and in-weights learning trade off: no model maintains both, and greater burstiness or more classes raise one and lower the other. If the marginal is instead a skewed [[Zipfian class distribution]] with exponent $\alpha$, both can co-exist: at $\alpha = 1$ the model keeps high in-context learning on the [[Four-shot two-way in-context evaluation]] and high in-weights learning of the ten most common classes on the [[In-weights evaluation of trained classes]], while rare classes are never memorized. The source reads the trade-off as a bias, because the labels are fixed across training and an in-context and an in-weights strategy give the same answer on the training data.

```quote
For all prior experiments, the training data were marginally distributed uniformly over classes, even if the data were non-uniform in other ways. [...] We postulated that we might achieve both types of learning in the same model by instead training on marginally-skewed distributions. [...] In between the two extremes, we observe a sweet spot at Zipf exponent = 1, where the model maintains high levels of both in-context learning and in-weights learning of common classes.
```

## Method

Empirical. [[chan2022data]] train transformers on 12800 classes with degree of burstiness $0.9$, varying the Zipf exponent of the marginal over classes from $0$ (uniform) upwards, and evaluate in-context learning and in-weights learning separately on common classes (the ten most common) and rare classes. Results are means over the evaluation window $[400\text{k}, 500\text{k}]$ training steps, over 3 seeds (Appendix A and Section 3.2 of the source).

## Remarks

- The sweet spot at $\alpha = 1$ is regime-specific: the source says the exponent at which both modes co-exist may differ in another training regime (Section 3.2 of [[chan2022data]]).
- The source notes that a Zipf exponent of 1 corresponds approximately to the skew of many natural languages, and reads the co-existence as a possible account of how large language models keep both capabilities.
- Under uniform training the models that start with an in-context bias can drift to in-weights learning over the course of training (Sections 3.1 and 4 of [[chan2022data]]).
- This result and [[A transformer trained on bursty data with rare classes learns in context]] share the setup; the difference is the marginal over classes, uniform here and varied in Section 3.2.
