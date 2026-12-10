---
type: result
summary: On MNIST, adding the task of matching a large network's soft targets to the training of a small network, as its only regularizer, brings it from 146 to 74 test errors, against 67 for the large network.
rigor: empirical
provenance: published
source: "[[hinton2014distilling]]"
locator: "Section 3"
assumes: ["[[MNIST]]", "[[Cross-entropy loss]]", "[[Rectified linear activation]]", "[[Knowledge distillation (definition)]]"]
unreported: [initialization, algorithm]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Knowledge distillation]]"]
review: draft
---

On [[MNIST]], a network with two hidden layers of 1200 rectified linear units, trained on all 60,000 training images with dropout and weight constraints, makes 67 test errors. A smaller network with two hidden layers of 800 rectified linear units and no regularization makes 146 test errors. When matching the soft targets of the large network at a temperature of 20 is added to its objective as its only regularizer, the same small network makes 74 test errors.

```quote
To see how well distillation works, we trained a single large neural
net with two hidden layers of 1200 rectified linear hidden units on
all 60,000 training cases. The net was strongly regularized using
dropout and weight-constraints as described in [5]. Dropout
can be viewed as a way of training an exponentially large ensemble of
models that share weights. In addition, the input images were jittered
by up to two pixels in any direction. This net achieved 67 test
errors whereas a smaller net with two hidden layers of 800 rectified
linear hidden units and no regularization achieved 146 errors. But if
the smaller net was regularized solely by adding the additional task
of matching the soft targets produced by the large net at a
temperature of 20, it achieved 74 test errors. This shows that soft
targets can transfer a great deal of knowledge to the distilled model,
including the knowledge about how to generalize that is learned from
translated training data even though the transfer set does not contain
any translations.
```

## Method

The large network and the small one have two hidden layers of rectified linear units, of width 1200 and 800. The large network is trained on the 60,000 training images of MNIST with dropout and weight constraints, and its inputs are jittered by up to two pixels in each direction; the small network is trained on the same images without regularization. For the distilled small network, the objective is the sum of the cross-entropy against the hard labels and the cross-entropy against the large network's softened distribution at temperature 20, the second being the only regularizer. The transfer set is the MNIST training set and contains no translated images. The numbers are test errors on the MNIST test set. The paper does not report the initialization, the optimizer or the learning rate of either network.

## Remarks

- The small network is not trained on the soft targets alone: the hard-label cross-entropy is still in its objective, and matching the soft targets is what regularizes it.
- The temperature is a number of the experiment and not a condition of the finding. The paper reports that temperatures above 8 gave similar results for networks of 300 or more units per layer, and that temperatures between 2.5 and 4 worked best for 30 units per layer.
