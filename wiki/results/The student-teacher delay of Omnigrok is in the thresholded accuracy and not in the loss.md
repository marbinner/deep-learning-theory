---
type: result
summary: A tanh network trained on the outputs of another one shows a late jump of an accuracy defined by an error threshold, while its training and test losses follow each other throughout.
rigor: empirical
provenance: published
source: "[[kumar2023grokking]]"
locator: "Sections 16.2 and 16.3, Figures 17 and 18; Sections 8.3.1 and 14"
assumes: ["[[Teacher-student setup (definition)]]", "[[Isotropic Gaussian covariates]]", "[[AdamW]]"]
unreported: [initialization, objective, regime]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Multilayer perceptron]]"]
supports: ["[[The grokking jump can be an artifact of thresholding two losses that decay together]]"]
about: ["[[Grokking]]"]
review: draft
---

A student network learns the outputs of a teacher network on standard Gaussian inputs. Both are fully connected networks with five inputs, two hidden layers of width 100, five outputs and tanh activations. The task comes from [[liu2022omnigrok|the Omnigrok paper]], where a doubled initial weight norm of the student induces [[Grokking]]. It is a regression task, and a point counts as correct if the output is within a fixed threshold of the label.

- One and the same run appears to grok for some thresholds and not for others.
- Its training loss and test loss follow each other over the whole of training, and the authors find nothing surprising in them.

They conclude that the delay on this task comes from the choice of the threshold, and that grokking in accuracy does not imply grokking in the loss.

```quote
We now examine its loss curves (below, left) and see they are entirely unremarkable. [...] Therefore, grokking in accuracy does not imply grokking in loss. [...] The loss curves show that there is nothing particularly surprising happening in the network over the course of training; the train loss tracks the test loss throughout. “Grokking” on the corresponding accuracy curves is thus a mirage arising from sweeping over thresholds $\theta$ used to define “accuracy” on this regression task, and choosing a $\theta$ that generates a striking plot.
```

## Method

The authors take the task from the Omnigrok paper and compute the accuracy of one training run at several thresholds (Figure 17). They then plot the training and test loss of the task (Figure 18). In an earlier figure on the same task the threshold is 0.001 (Figure 8). For Figures 17 and 18 they do not state the initial weight norm, the loss function, the weight decay, the learning rate, the number of samples or the number of seeds.

## Remarks

- The delay exists only in the thresholded accuracy. For this reason the note does not say that its setting shows grokking.
- The supported explanation was put forward for linear models by other authors. This run shows the same effect in a nonlinear network.
- The paper is not uniform on this task. In Section 14 it calls the accuracy curves of the same task grokking "even though the loss curves look different: the key is delayed generalization".
- The finding is about regression. For modular arithmetic, a classification task, the authors say that there is a natural notion of accuracy (Section 16.2).
- Results that read a delay off the thresholded accuracy of this task, among them the student-teacher part of the Omnigrok paper, do not by themselves show a delay in the test loss.
- The source writes the threshold as `θ`.
