---
type: result
summary: Making the meaning of an item dynamic — several labels per class, or variation within a class — biases a transformer towards in-context learning and away from in-weights learning.
rigor: empirical
provenance: published
source: "[[chan2022data]]"
locator: "Section 3.1 and Figures 4 and 5"
assumes: ["[[Bursty Omniglot image-label sequences]]", "[[Bursty training sequences]]", "[[Fixed label for each class across training]]", "[[Transformer on image-label sequences]]", "[[Softmax cross-entropy loss on the query label]]", "[[Four-shot two-way in-context evaluation]]", "[[In-weights evaluation of trained classes]]", "[[Adam]]"]
shows: ["[[In-context learning]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
review: draft
---

Train a [[Transformers|transformer]] on [[Bursty Omniglot image-label sequences]] with a [[Fixed label for each class across training|fixed label per class]] and degree of burstiness $0.9$, under the [[Softmax cross-entropy loss on the query label]] and [[Adam]], but make the meaning of each item dynamic in one of two ways: assign each class several possible labels and pick the label shown after each image randomly among them, consistently for all presentations of a class within one sequence (label multiplicity), or vary the images within a class — from a single image, to Gaussian pixel noise resampled per presentation, to the full 20-exemplar [[Omniglot]] classes (within-class variation). Then in-context learning on the [[Four-shot two-way in-context evaluation]] tends to increase and in-weights learning on the [[In-weights evaluation of trained classes]] decreases; the source reads this as the harder generalization problem preferentially hampering in-weights learning more than in-context learning, and notes that both effects are upper-bounded by the difficulty of within-class generalization.

```quote
In Fig 4, we see that increasing the ‘label multiplicity’ (the number of labels per class) also increases in-context learning. [...] To our surprise, we found that greater within-class variation leads to greater in-context learning (Fig 5). In other words, making the generalization problem harder actually made in-context learning emerge more strongly – it preferentially hampered in-weights learning more than it hampered in-context learning.
```

## Method

Empirical. [[chan2022data]] vary the number of labels per class in the label-multiplicity experiments, and the within-class variation in three conditions — a single image per class, Gaussian pixel noise resampled for each presentation, and the full 20 Omniglot exemplars per class — with burstiness fixed at $0.9$. The experiment of Figure 5 was run with 3 seeds each (Appendix A of the source); the source states this for its Figures 5 and 6, of which only Figure 5 belongs to this result (Figure 6 is the Zipfian experiment of Section 3.2).

## Remarks

- Both interventions weaken the fixed-label condition on the training data while keeping it within a sequence: the label of a class shown several times in one sequence is consistent for all its presentations.
- The effects are upper-bounded by the difficulty of within-class generalization: the full-Omniglot condition is more difficult than the rest (Figure 5 of [[chan2022data]]).
- The source reads these results as dynamic item meanings of the kind common in natural data such as language (it names no particular phenomenon, such as polysemy or synonymy), and as further evidence that distributional properties of the training data drive in-context learning.
- This result shares the setup of [[A transformer trained on bursty data with rare classes learns in context]]; the difference is the dynamism of the item meanings, which that result holds fixed.
