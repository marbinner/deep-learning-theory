---
type: result
summary: A two-layer quadratic network trained by full-batch gradient descent with the squared loss and no explicit regularization groks many modular arithmetic tasks, once enough epochs are run and the training fraction is large enough.
rigor: empirical
provenance: published
source: "[[gromov2023grokking]]"
locator: "Sections 2, 4 and 4.1, Figure 1"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Two-layer quadratic network (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]", "[[Gradient descent (definition)]]", "[[Standard normal initialization of a two-layer network]]"]
unreported: [regime]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Grokking]]"]
supports: ["[[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]"]
contradicts: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
review: draft
---

Train a [[Two-layer quadratic network (definition)|two-layer quadratic network]] on a [[Modular arithmetic task (definition)]] with the [[Squared loss|squared loss]] and [[No explicit regularization|no explicit regularization]], by full-batch [[Gradient descent (definition)|gradient descent]] from the [[Standard normal initialization of a two-layer network|standard normal initialization]], and run it for many epochs with a training fraction $\alpha$ that is large enough. Then, for many modular functions, the training loss falls first and the test accuracy stays near chance, and much later the test accuracy rises to near one: the network [[Grokking|groks]] the task. The test loss is non-monotonic and reaches a local maximum just before the rise. The periodic structure of the weights and activations has not formed when the training set is fitted; it forms in the same period in which the test accuracy rises. If $\alpha$ is too small, generalization does not happen even after long training.

Regularization and adaptive optimizers are not needed for this, and they change how soon it happens and at which fraction: the source reports that regularization and adaptive optimizers, among them AdamW, gradient descent with weight decay and momentum, SGD with batch normalization and gradient descent with dropout, make grokking happen after fewer epochs and at a smaller $\alpha$.

> [!notation]
> - $\alpha$ — the training fraction: the share of the $P^2$ pairs in the training set.

```quote
Under this minimal setting grokking occurs consistently for many modular functions, provided enough epochs of training have taken place and the fraction of data used for training, [...] is sufficiently large (if $\alpha$ is too small, generalization is not possible even after long training time). By adjusting width $N$, at fixed $\alpha$, we can tune between underparametrized and overparametrized regimes. The ‘simplest’ optimizer that leads to grokking is the full-batch gradient descent. No explicit regularization is necessary for grokking to occur. We have tried other optimizers and regularization methods such as AdamW, GD with weight decay and momentum, SGD with Batchnorm, and GD with Dropout. Generally, regularization and the use of adaptive optimizers produce two effects: (i) grokking happens after a smaller number of epochs and (ii) grokking happens at smaller $\alpha$. [...] The periodic structure in weights and activations does not form at that point. [...] It is during that time grokking and feature formation take place.
```

## Method

The network is the two-layer quadratic network without biases of width $m$, in the mean-field parametrization, with one-hot inputs of dimension $2P$ and one-hot outputs of dimension $P$, trained with the squared loss by full-batch gradient descent on a fraction $\alpha$ of the $P^2$ pairs. The run of Figure 1 uses $\alpha = 0.49$; the paper varies the width and the fraction, and reports the epochs qualitatively rather than as a fixed budget. The test loss and accuracy are evaluated on all pairs that are not in the training set. The paper also reports the same behavior with AdamW, with gradient descent and weight decay or momentum, with SGD and batch normalization, and with dropout, and says the general behaviour is insensitive to the optimizer, the loss function and the modular function.

## Remarks

- The norms of the weight matrices do not fall before the transition: the source sees no large increase, and reports that they start to grow at the onset of grokking (Figure 1b).
- The paper gives the training fraction of its runs ($\alpha = 0.49$ in Figure 1) but no width value; it varies the width in Figure 4, and it gives no condition on the sizes in the sense of a scaling regime. This note therefore records no condition on the regime.
- The claim that no regularization is necessary is the paper's. It is narrower than it may look: [[nanda2023progress]] reports that one-layer transformers on modular addition do not grok without weight decay or another regularizer, under a different architecture, loss and optimizer. The two observations are on different settings and neither is universal.
- The paper says that random feature models, such as infinitely wide networks in the neural tangent kernel regime, do not exhibit grokking on tasks that involve modular functions (Section 5.1). That sentence is the paper's reading of its own results and of the literature, not a theorem it proves.
- In a run with [[AdamW]] the source measures how periodic the weights are (Section 4.3, Figure 5). The measure rises slowly from the start of training and faster from about the time at which the test accuracy rises. It goes on growing fast after the test accuracy has reached 100%, and levels off only later. So the structure begins to form before the rise and is not complete when the rise ends.
