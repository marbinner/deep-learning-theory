---
type: result
summary: Many one-layer transformers trained on modular addition with AdamW and weight decay generalize late without any slingshot, while two-layer ones show slingshots.
rigor: empirical
provenance: published
source: "[[nanda2023progress]]"
locator: "Appendix D.2; Section 3; Appendices C.2 and E.1"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Full-batch training]]", "[[Cross-entropy loss]]"]
unreported: [initialization, regime]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]", "[[Slingshot mechanism]]"]
review: draft
---

Transformers are trained on [[Modular addition task|modular addition]], in the main runs modulo 113, with the cross-entropy loss, [[AdamW]] and [[Weight decay (definition)|weight decay]].

- Many of the one-layer models show no slingshots and still generalize long after they have fit the training set.
- The two-layer models show significant slingshots during training.
- Slingshots can be induced in a one-layer model by lowering the numerical precision of the loss computation, which rounds many gradients to zero.

The authors conclude that slingshots are unnecessary for [[Grokking]] when weight decay or another regularization is present.

```quote
We were even able to induce slingshots on a 1-layer by reducing the precision of the loss calculations (as this causes many gradients to round to 0 and thus greatly increases the differences in scale of gradients). [...] However, as many of our 1-layer models do not exhibit slingshots but nonetheless grok, the slingshot mechanism is unnecessary for grokking to occur, in the presence of weight decay or other regularization.
```

## Method

The main model is a one-layer transformer with ReLU activations, token embeddings of dimension 128, four attention heads, 512 units in the multilayer perceptron and no layer normalization. It is trained on 30 per cent of all pairs with full-batch AdamW, learning rate 0.001 and weight decay 1, for 40,000 epochs (Section 3). The loss is the cross-entropy (Appendix E.1). The appendix does not say how many one-layer models were free of slingshots, how a slingshot was identified, or which precision induced them.

In the main setting the delay is in the test loss as well as in the accuracy, over five random seeds (Figure 2). The accuracy is a classification accuracy and has no error threshold.

## Remarks

- The result is outside the scope of [[Grokking without explicit regularization happens at the onset of slingshots of an adaptive optimizer]], which concerns training without regularization. It speaks only against a wider reading, in which every late generalization needs a slingshot.
- The authors say that slingshots do occur together with grokking in runs without weight decay, and speculate that they act there as an implicit regularization.
- [[prieto2025grokking]] say that this effect of the precision is very similar to [[Softmax Collapse of the float32 cross-entropy computation|Softmax Collapse]] (Section 6). [[Slingshot spikes disappear in double precision while early edge-of-stability oscillations remain]] reports the converse experiment.
