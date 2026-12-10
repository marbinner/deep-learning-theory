---
type: result
summary: "A convolutional network trained through 2000 binary classification tasks from ImageNet falls from 89% to 77% accuracy, about the level of a linear classifier, by the last task."
rigor: empirical
provenance: published
source: "[[dohare2023maintaining]]"
locator: "Section 2, Figure 1"
assumes: ["[[ImageNet]]", "[[Binary classification task]]", "[[Rectified linear activation]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
unreported: ["initialization"]
shows: ["[[Loss of plasticity]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On a sequence of 2000 [[binary classification task]]s built from [[ImageNet]] — each task distinguishes two of its 1000 classes, using the 32 by 32 downsampled images, with 600 training and 100 test images per class — a convolutional network with three convolutional layers and three fully connected layers, the first two fully connected layers [[Rectified linear activation|rectified]] and the last linear, trained on the [[cross-entropy loss]] by [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]] for 250 passes over each task's training set, classifies 89% of the test images correctly on an early task and 77% on the 2000th, which the authors report is about the accuracy of a linear classifier. The output weights are set to zero at every task change, and the network is initialized once, before the first task.

```quote
In ImageNet, binary classification performance dropped from 89% accuracy on an early task down to 77%, about the level of a linear network, on the 2000th task. [...] The network had poor performance on the 2000th task for all hyperparameter values. [...] We have observed this pattern for many network architectures, hyperparameters, and optimizers.
```

## Method

The pairs of classes are drawn at random without replacement, so the 2000 tasks are distinct, and the same sequence is used for every hyperparameter setting. The network has three convolutional layers with 32, 64 and 128 filters, each followed by max-pooling, then two fully connected layers of 128 rectified units and an output layer of two units. Training is stochastic gradient descent with momentum $0.9$ on the cross-entropy loss, with mini-batches of 100, for 250 epochs per task, at step sizes $0.01$, $0.001$ and $0.0001$; 30 runs are made for each setting, varying the sequence of tasks and the other randomness. Accuracy is the percentage of the 200 test images classified correctly, and the second panel of the figure averages it over bins of 50 consecutive tasks. The paper reports the same pattern for a wide range of architectures, hyperparameters and optimizers, and one of the authors reproduced the experiment independently (Section 2).

## Remarks

- Resetting the output weights at each task change gives the network information about when the task changes, which the later experiments of the paper do not give it; the authors use it here because introducing new heads for new classes is the standard practice in deep continual learning (Section 2).
- The accuracy on the 2000th task is compared with that of a linear classifier, which the paper calls the linear baseline; the comparison is the authors' and this note reports it as they state it.
