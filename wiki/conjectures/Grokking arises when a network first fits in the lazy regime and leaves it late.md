---
type: conjecture
summary: "Generalization is delayed when a network first fits its training set in the lazy regime, with a tangent kernel misaligned with the labels, and learns features only later; claimed as sufficient, not as necessary."
status: open
provenance: published
source: "[[kumar2023grokking]]"
locator: "Abstract, Section 4 and Appendix 14"
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

Delayed generalization can arise because a network first fits its training set in the [[Lazy training|lazy regime]] and leaves that regime late. While training is lazy, the network behaves like its linearization at the initialization, so its first fit is that of a kernel method with the initial [[Neural tangent kernel (definition)|tangent kernel]]. The test loss falls only later, when the network learns features. The source argues that this happens under three conditions:

- the top eigenvectors of the initial tangent kernel are misaligned with the labels;
- the training set is large enough for the network to generalize eventually, but not so large that the training loss tracks the test loss throughout;
- training starts in the lazy regime.

The mechanism is claimed to be sufficient for grokking, not necessary.

```quote
We propose that the grokking phenomenon, where the train loss of a neural network decreases much earlier than its test loss, can arise due to a neural network transitioning from lazy training dynamics to a rich, feature learning regime. [...] We argue this delayed generalization arises when (1) the top eigenvectors of the initial neural tangent kernel and the task labels $y(x)$ are misaligned, but (2) the dataset size is large enough so that it is possible for the network to generalize eventually, but not so large that train loss perfectly tracks test loss at all epochs, and (3) the network begins training in the lazy regime so does not learn features immediately. [...] evidence that the transition from lazy to rich dynamics is a sufficient but not necessary mechanism underlying delayed feature learning on general tasks and settings.
```

## Remarks

- **Three papers, one first phase.** All three say that the first fit is a kernel fit that does not suit the task. They differ in what ends it. In [[kumar2023grokking]] gradient descent does, without regularization. In [[lyu2023dichotomy]] weight decay does, at a time close to the logarithm of the scale of the initial weights divided by the weight decay. In [[mohamadi2024why]], for modular addition, it is a tiny penalty on the largest weight when the squared loss is used, and the bias of gradient descent towards a large margin when the cross-entropy loss is used.
- **The early phase is not the same thing in each.** In [[lyu2023dichotomy]] the norm of the weights changes much during the kernel phase and only their direction stays near its start. That is weaker than laziness in the sense of [[kumar2023grokking]], where the network stays close to its linearization.
- **What would speak against it.** A run that meets the three conditions and groks, but whose tangent kernel has already turned towards the task before the training set is fitted. Or a delay that does not respond when the output scale, or the alignment of the initial kernel, is changed. Grokking without a lazy phase would not, because necessity is not claimed.
- **Where the source itself sees less.** In its one-layer transformer on modular addition, trained with AdamW and weight decay, the loss "quickly deviates from its linearization, despite the presence of grokking" (Appendix 14). In its student-teacher task the training loss tracks the test loss, and the delay is only in the accuracy, which depends on the threshold that defines it (Appendix 16.3).
- **A dispute about its reach.** [[mallinar2024emergence]] say that a transition from lazy to rich training cannot be a general explanation of grokking. Their Recursive Feature Machine groks while its features improve from the first iterations, and they report no significant evidence of the transition in their networks. This bears on necessity, which is not claimed here.
- **Next to other explanations.** [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] also predicts that larger initial weights lengthen the delay. The two come apart when the output scale is changed at a fixed weight norm, and when the norm grows while the network groks, as in two tasks of the source (Section 3). [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]] can hold together with this one: the lazy start says why the first fit is poor, and the drift says what ends it when there is weight decay. [[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]] claims no early phase in which the features stand still.
