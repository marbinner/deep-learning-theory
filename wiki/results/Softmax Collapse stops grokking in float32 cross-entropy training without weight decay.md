---
type: result
summary: On modular addition with a multilayer perceptron, float32 Softmax Collapse stops generalization without weight decay, while float64 delays it and StableMax avoids it.
rigor: empirical
provenance: published
source: "[[prieto2025grokking]]"
locator: "Section 3.2 and Section 3.3, Figures 2 and 4"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[AdamW]]", "[[Full-batch training]]", "[[Softmax Collapse of the float32 cross-entropy computation]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, regime]
supports: ["[[Scaling of the logits after overfitting delays generalization under the cross-entropy loss]]"]
contradicts: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
about: ["[[Grokking]]", "[[Slingshot mechanism]]"]
review: draft
---

On modular addition modulo 113 with a two-hidden-layer ReLU multilayer perceptron of width 200 trained in full batch with AdamW, zero weight decay and cross-entropy loss, the source reports that test accuracy stops improving when a growing fraction of samples enter Softmax Collapse: the computed loss becomes exactly zero and the correct-class gradient rounds to zero. The stopping point arrives earlier in float32 than in float64, and at smaller training fractions it can arrive before test accuracy rises at all. Replacing softmax cross-entropy by the source's numerically stable StableMax cross-entropy prevents Softmax Collapse and produces grokking without weight decay. The norm of the weights increases substantially while this happens.

```quote
Here we hypothesize that as the size of the dataset decreases, overfitting becomes easier and Softmax Collapse (SC) happens earlier. To quantify this, we train an MLP without regularization on modular addition using different levels of FP precision, and calculate at every training epoch the fraction of samples that result in SC as per Eq. 2.
The results support our hypothesis that SC is responsible for the model’s failure to generalize (Fig. 2). Specifically, we see that generalization stops when SC begins – and that this happens earlier under $\mathrm{float32}$ than under $\mathrm{float64}$ (Fig. 2(b)). Furthermore, this point is reached earlier as the dataset size decreases until it is reached before making any progress in the test accuracy, resulting in the common picture of no grokking without regularization (Fig. 2(a)). [...] Notably, this happens while the norm of the weights increases substantially (Fig. 4, middle).
```

## Method

The source trains a two-hidden-layer multilayer perceptron of width 200 with ReLU activations and a one-layer transformer with four attention heads in full batch with cross-entropy loss and AdamW or SGD, with weight decay zero unless stated otherwise (Section 2.1 and Section 2.2). It uses modular addition modulo 113 at several training fractions and also reports sparse parity and a subset of MNIST. In Figure 2 it trains the multilayer perceptron on modular addition at 40%, 60% and 70% training fractions in float32 and float64, and counts at each epoch the fraction of samples satisfying the Softmax Collapse condition of Equation (2); in Figure 4 it replaces softmax by StableMax on modular addition, sparse parity and MNIST without weight decay. The source does not report the initialization or an asymptotic size regime.

## Remarks

- The result is about Softmax Collapse, not the slingshot cycles. In Appendix H the source calls slingshots a different instability that appears with adaptive optimizers and can permit grokking, whereas Softmax Collapse can affect any model trained with softmax cross-entropy and prevents grokking. It says that whether and how slingshots are caused by Softmax Collapse remains open, and notes that slingshots can disappear when using float64.
- In Appendix I the source reports that a large Adam denominator constant can stop grokking before Softmax Collapse because the constant dominates the second moment in a regime of extremely low loss and gradients, which is an alternative explanation of why increasing that constant halts slingshots and grokking.
- The source does not claim that Softmax Collapse causes slingshots.
- What this result supports in [[Scaling of the logits after overfitting delays generalization under the cross-entropy loss]] is the second clause, that without regularization learning ends in Softmax Collapse. It does not test the first, that the scaling of the logits causes the delay: [[Removing the gradient component along the weights removes the overfitting phase before generalization]] does.
