---
type: result
summary: "In image classifiers trained on CIFAR-10, the trace of the Fisher information matrix rises early in training and then falls while test accuracy keeps improving, and the sensitivity to a blur deficit follows it."
rigor: empirical
provenance: published
source: "[[achille2017critical]]"
locator: "Section 3 and Figure 4"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Learning rate annealed by a constant factor each epoch]]"]
unreported: [initialization, regime]
shows: []
quantity: ["[[Trace of the Fisher information matrix]]"]
uses: []
models: []
architectures: ["[[Convolutional networks]]"]
review: draft
---

In the convolutional networks trained on [[CIFAR-10]] in the source (a ResNet-18 and an All-CNN, with the [[Cross-entropy loss|cross-entropy loss]], [[Stochastic gradient descent (definition)|stochastic gradient descent]] with batch size $128$, weight decay $0.001$ for the All-CNN and $0.0005$ for the ResNet-18, data augmentation with random translations up to $4$ pixels and random horizontal flipping, and a [[Learning rate annealed by a constant factor each epoch|learning rate annealed by a constant factor each epoch]]), the [[Trace of the Fisher information matrix|trace of the Fisher information matrix]] of the weights rises rapidly during the initial phase of training and then decreases once test accuracy begins to plateau, while test accuracy keeps slowly improving. The sensitivity of the final test accuracy to a blur deficit of fixed length, introduced over a sliding window of training, follows the course of the trace (Section 3 and Figure 4 of [[achille2017critical]]).

```quote
While during an initial phase the network acquires information about the data, which results in a large increase in the strength of the connections, once the performance in the task begins to plateau, the network starts decreasing the overall strength of its connections. However, this does not correspond to a reduction in performance, rather, performance keeps slowly improving. [...] In Figure 4 we see that the sensitivity closely follows the trend of the FIM.
```

## Method

The source trains an All-CNN and a ResNet-18 on CIFAR-10 with stochastic gradient descent, batch size 128, cross-entropy loss, weight decay 0.001 for the All-CNN and 0.0005 for the ResNet-18, data augmentation with random translations up to 4 pixels and random horizontal flipping, and a learning rate annealed by a factor of 0.97 at each epoch, starting from 0.05 for the All-CNN and 0.1 for the ResNet-18 (Appendix A.1 of the source). It computes the trace of the Fisher information matrix of the weights as an expectation over the training images and labels drawn from the model posterior, approximated by Monte-Carlo sampling; for ResNets it uses this expression directly and for other architectures a noise-injection estimator (Section 3 and Appendix A.2). The sensitivity to a deficit is the increase in final test error over the baseline when the image blur deficit is applied over a window of 40 or 60 epochs starting at a given epoch (Figure 1 and Section 3 of the source); Figure 4 plots this sensitivity alongside the trace of the Fisher information matrix, and the source fits the trace as an exponential function of the sensitivity (Appendix A.3 of the source).

## Remarks

- The evidence is empirical: the source tracks the trace and the deficit sensitivity over the runs it shows, and it fits the trace as a simple exponential function of the sensitivity (Appendix A.3 of the source).
- The source reads the rise and fall as a memorization phase followed by a reorganization or forgetting phase, and calls the loss of the ability to redistribute information between layers a loss of "Information Plasticity"; that reading is an interpretation of the traces (Section 3 of the source).
