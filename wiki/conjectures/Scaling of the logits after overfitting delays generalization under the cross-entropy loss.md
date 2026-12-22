---
type: conjecture
summary: Once a network fits its training set under cross-entropy, its updates mostly scale the logits, which lowers the loss without changing any decision and so delays generalization or, in finite precision, stops learning.
status: open
provenance: published
source: "[[prieto2025grokking]]"
locator: "Abstract; Sections 1, 4, 5 and 7"
assumes: ["[[Cross-entropy loss]]", "[[Full-batch training]]"]
models: ["[[Modular arithmetic tasks]]", "[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

Under the [[Cross-entropy loss|cross-entropy loss]], once a network has reached full training accuracy, its updates are dominated by a direction that only scales the logits, in most cases by scaling the weights. The loss falls, the decision boundary stays where it is, and generalization is delayed.

Without regularization the logits grow until floating-point rounding in the softmax sets gradients to zero ([[Softmax Collapse of the float32 cross-entropy computation|Softmax Collapse]]). Learning then stops, in some runs before the test accuracy has risen at all. Weight decay leads to generalization because it eventually opposes the scaling.

The authors claim that this explains the delay in grokking tasks, and why generalization often does not come without regularization. They do not claim it for the squared loss, which larger logits often do not lower.

```quote
We show that this scaling of the logits explains the delay in generalization characteristic of grokking, and eventually leads to SC, stopping learning altogether. [...] We find that after reaching 100% training accuracy, gradient updates are dominated by an update direction we term naïve loss minimization (NLM). This direction does not change the model’s decision boundary, but still decreases loss by simply scaling the logits of the predictions, in most cases through scaling of parameters (see below). This means that the logits will continue to increase until they inevitably lead to SC and zero terms in the training gradient.
```

## Remarks

- There are two clauses, and evidence may bear on one alone. The first is that logit scaling causes the delay. The second is that logit scaling ends in Softmax Collapse, which stops learning. Removing the scaling direction from the gradient tests the first. Changing the precision or the softmax tests the second.
- The abstract says that the scaling "explains the delay". The conclusion is more careful and says that the findings "can explain" the delay and the frequent absence of generalization without regularization.
- The scaling direction is the direction of the weights only if scaling the weights scales the logits, as in a [[Homogeneous network|homogeneous network]]. The authors say that this holds approximately for many networks and exactly for the last layer of the models they use (Section 4).
- What would speak against it: a delay of the usual length under cross-entropy when the logits are kept from growing, or the same gain from removing the scaling direction under the squared loss. The second would point to the weight norm or to lazy training instead of the logits. The authors do not report that run. On the first, they add the norm of the logits to the loss and still see grokking without other regularization (Appendix C.1, Figure 11). They do not compare how long its delay is.
- Logit scaling is not the only cause that the authors name. The other is that these tasks are easy to overfit. When each integer is coded as a random binary vector of length 14 instead of a one-hot vector, training and test accuracy on modular addition rise together without regularization (Section 4.1).
- It is not a rival of [[Grokking arises when a network first fits in the lazy regime and leaves it late]]. The authors write that lazy dynamics "explain an important part of why scaling the weights delays generalization", and offer logit scaling as the reason that regularization is often needed to leave the lazy regime (Section 5.2).
- It differs from [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]], because the authors observe grokking while the weight norm grows (Section 3.3).
- On [[Grokking without explicit regularization happens at the onset of slingshots of an adaptive optimizer]], the authors suggest that slingshots could lead to generalization because they prevent full Softmax Collapse, and leave the link open (Appendix H).
- The authors do not tie the explanation to adaptive optimizers. With gradient descent whose learning rate is divided by the norm of the gradient, Softmax Collapse also puts an end to grokking (Appendix B.2).
