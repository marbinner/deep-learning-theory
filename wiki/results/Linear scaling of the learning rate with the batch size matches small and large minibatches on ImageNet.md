---
type: result
summary: On ImageNet with ResNet-50, multiplying the minibatch size and the learning rate by the same factor and warming the learning rate up gradually matches the small-minibatch training curve and validation error, up to a minibatch of about 8k.
rigor: empirical
provenance: published
source: "[[goyal2017accurate]]"
locator: "Section 2.1, Section 5.2 and Section 5.3"
shows: ["[[Linear scaling of the learning rate with the batch size]]"]
assumes: ["[[ImageNet]]", "[[Stochastic gradient descent with momentum]]", "[[Cross-entropy loss]]", "[[The initialization of the ResNet-50 in the large-minibatch experiments]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [regime]
review: draft
---

On [[ImageNet]], a ResNet-50 trained with [[Stochastic gradient descent with momentum|SGD with momentum]] on the [[Cross-entropy loss|cross-entropy loss]] matches the training curve of the minibatch of 256 after about 20 epochs when the minibatch size is multiplied by $\kappa$, the learning rate by $\kappa$ and the learning rate is warmed up linearly over the first five epochs; its validation error is within 0.14% of the baseline (23.74% against 23.60%, over five runs). The matching holds for minibatches from 64 to about 8k; the validation error rises beyond 8k and training diverges beyond 64k, even with the warmup. Without the warmup the scaled run ends about 1.2% higher in validation error, and a constant warmup makes the error spike when the rate jumps.

```quote
Our main result is that with gradual warmup, large minibatch training error matches the baseline training curve obtained with small minibatches, see Figure 2c. [...] After about 20 epochs, the small and large minibatch training curves match closely. [...] The gradual warmup variant has a validation error within 0.14% of the baseline (noting that std of these estimates is $\scriptstyle\sim$0.1%).
```

> [!notation]
> - $\kappa$ — the factor by which the batch size and the learning rate are multiplied.

## Method

The baseline is a ResNet-50 of the source's implementation, with Nesterov momentum of 0.9, weight decay 0.0001, the convolutional layers initialized with the He-normal scheme the source cites, the 1000-way last layer with a zero-mean Gaussian of standard deviation 0.01, the last batch-norm scaling coefficient at zero, and batch-norm statistics computed on 32 images per worker, and the reference learning rate, $0.1$ times the minibatch size over 256, reduced by a factor of ten at epochs 30, 60 and 80 (Section 5.1). The large-minibatch runs use 256 workers of 32 images each, a minibatch of 8k and a reference learning rate of 3.2; the gradual warmup starts at 0.1 and rises linearly to 3.2 over five epochs (Section 5.2). Each error is the median of the final five epochs of a run, reported as the mean and standard deviation of five independent runs (Table 1). The sweep of minibatch sizes from 64 to 64k in Figure 1 uses the same rule, with the warmup above the baseline, and minibatches of at least 12k simulated by gradient accumulation on one server (Section 5.3).

## Remarks

- The result is a measurement on one architecture and one data set, at the hyperparameters of the source. The paper says the square-root scaling rule of [[hoffer2017train]] — a learning rate of $0.1 \cdot \sqrt{32}$ for the minibatch of 8k — works poorly in these experiments (Section 5.3), and that keeping the rate fixed at 0.1 does too.
- The rule fails when the gradient changes over the $\kappa$ steps that the large step replaces, which is why the warmup is needed early in training; the source also notes that results are more sensitive to the learning rate at 8k than at 256 (Section 5.3).
- The source keeps the batch-norm statistics at a fixed 32 images per worker so that the loss being optimized does not change with the minibatch size (Section 2.3); this is a condition of the measurement and not of the rule.
