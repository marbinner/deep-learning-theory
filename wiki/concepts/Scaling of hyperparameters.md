---
type: concept
summary: "How the optimal learning rate and batch size change with model size and data."
home: "[[Scale and emergence]]"
prerequisites:
  - "[[Stochastic gradient descent (definition)]]"
  - "[[Maximal update parametrization]]"
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The optimal learning rate and the optimal batch size change with model size and data in ways that the width-scaling parametrizations predict: in the maximal update parametrization the optimal learning rate is stable across width, and the batch size that pays is the one the gradient noise scale sets.

**Scaling of hyperparameters** is the study of how the hyperparameters of training — above all the learning rate and the batch size, and next the per-layer learning rates that the width-scaling parametrizations of [[Maximal update parametrization|muP]] prescribe — must change as the model, the data and the compute budget grow, and of how much of a run tuned at one scale can be reused at another. It matters because a training run of the largest models costs more than the tuning of every smaller one put together: the practice of muTransfer ([[yang2021tensor]]) is to tune a small model and transfer its hyperparameters to a large one, and the practice of large-batch training ([[goyal2017accurate]], [[mccandlish2018empirical]]) is to raise the batch size and rescale the learning rate with it. The wiki's statements on this page say what is known about such scalings: that the optimal learning rate is stable in the maximal update parametrization, that the standard parametrization admits only a learning rate of order one over the width, that the batch-size scalings are the linear rule, the square-root rule and the critical batch size, and that the optimal split of a compute budget between model size and data is a power law — and they say what is still contested, above all whether muP is the only parametrization that transfers hyperparameters, which [[everett2024scaling]] answer in the negative.

## Intuition

The learning rate of a layer enters the dynamics through the change it makes to the activations of the layer below, which is the product of the learning rate, the gradient of that layer and the activations entering it. As the width grows, the gradient of a layer shrinks or grows with it, and a learning rate that is right at one width is wrong at another: the logits either blow up or the features freeze. The parametrizations of [[Parametrizations and scaling limits]] fix this by choosing the width scaling of each layer's learning rate so that every layer's contribution to the activations stays of order one in the width. The maximal update parametrization makes the change of the activations of the last hidden layer of order one, and with it the optimal learning rate approximately independent of the width, so a rate tuned at a small model is near-optimal at a large one; the standard parametrization, by contrast, admits only a learning rate of order one over the width, and at that rate its infinite-width limit is the kernel limit.

The batch size enters differently. A step on a batch is a step on the true gradient plus noise whose covariance shrinks with the batch size, and the learning rate sets the length of the step. The two combine in the noise scale of the trajectory: multiplying the batch size and the learning rate by the same factor leaves it fixed, which is why [[smith2018decay]] find that a decaying schedule can be replaced by a growing batch and why [[goyal2017accurate]]'s linear rule matches the small-batch curve up to a batch of about 8k on ImageNet. Below the [[Gradient noise scale|gradient noise scale]] a larger batch shortens training almost in proportion; above it the batch is already close to the true gradient and a larger batch spends compute without progress, so the batch size that pays is the one the noise scale sets — [[mccandlish2018empirical]] call it the critical batch size, and it is the quantity that grows with the model and the data in the compute-optimal allocations of [[kaplan2020scaling]] and [[hoffmann2022training]].

The two scalings are independent dials: the width scaling of the learning rates is about what a layer can learn per step at a given width, the batch-size rule is about how much noise a step carries at a given budget, and the two meet only in the recipe of a run.

## The smallest model that shows it

A single-hidden-layer network trained one example at a time already shows both mechanisms. In the standard parametrization a learning rate larger than order $1/m$ makes the logits blow up after one step, because the updated output weights become correlated with the new hidden activation; at the order-one-over-$m$ learning rate that keeps them bounded, the change of the hidden preactivation is of order $1/m^{3/2}$ and the infinite-width limit is the kernel limit. In the maximal update parametrization the same network's logits stay bounded at a learning rate of order one, the first layer's learning rate is $m$ times the base rate and the output layer's is $1/m$ times it, and the change of the hidden activation is of order one: the features move and the limit learns. The same two networks, trained at two widths, have optimal learning rates that differ by an order of magnitude in the standard parametrization and coincide in the maximal update parametrization, as measured on CIFAR-10 in the next section.

For the batch size, the smallest model is the quadratic loss near its minimum of [[mccandlish2018empirical]], in which the learning rate and the batch size enter the noise scale only through their ratio; [[Batch size and learning rate scaling]] works this out.

## Formal statement

The width side. The maximal update parametrization is the scaling in which every layer of a wide network is updated as much as the width allows, and it is what makes the optimal learning rate of the next result stable across width.

![[Maximal update parametrization (definition)]]

The contrast with the usual scaling is a theorem:

![[The standard parametrization admits only a learning rate of order one over the width, and then learns no features]]

and the measurement that the optimal learning rate of a wide network is stable in the maximal update parametrization, while in the standard parametrization it moves by about an order of magnitude across width:

![[The optimal learning rate of a wide MLP on CIFAR-10 is stable across width in the maximal update parametrization]]

The width side is not the last word, however. The next two results are the alignment-general stability theory of [[everett2024scaling]] and its experiment on Transformers up to 26.8 billion parameters: every parameterization — standard, neural tangent, muP and mean field — transfers its optimal base learning rate across width once each layer is given the per-layer learning rate exponent its alignment assumption prescribes and the per-layer constants are tuned at a base width, and with those per-layer rates the standard parameterization beats muP under Adam.

![[Per-layer learning rate with alignment-general exponents]]

![[Every parameterization transfers its optimal learning rate across width with per-layer rates]]

![[A per-layer learning rate prescription for standard parameterization outperforms muP with Adam]]

The batch side. The linear rule and the quantity it preserves:

![[Linear scaling of the learning rate with the batch size]]

![[Noise scale of the SGD trajectory]]

The measurement of the linear rule against a small-minibatch baseline on ImageNet:

![[Linear scaling of the learning rate with the batch size matches small and large minibatches on ImageNet]]

The scale beyond which a larger batch no longer pays, and the quantity that predicts it:

![[Gradient noise scale]]

![[The critical batch size is predicted by the gradient noise scale]]

The two versions of the compute-optimal allocation of a training budget between model size and data — [[kaplan2020scaling]] with its batch size grown as the 0.24 power of compute, and [[hoffmann2022training]] with model size and data grown in equal proportion:

![[Compute-optimal allocation of the training budget]]

![[Compute-optimal allocation scales parameters and data equally]]

## Evidence and limits

Every statement above is either proved in the infinite-width limit for a multilayer perceptron trained by stochastic gradient descent, or measured on finite networks; neither half reaches the architecture in use as a theorem.

The proved side is [[yang2021feature]]'s: the standard parametrization admits only a learning rate of order $1/m$ over the width and learns no features in the limit, for tanh or smooth-relu activations and wide hidden layers. The measured side of the width scaling starts with [[yang2021tensor]]: on CIFAR-10 the optimal learning rate of a two-hidden-layer ReLU MLP is the same at width 128 and at width 8192 in muP, and the source reports transfers from 13M and 40M-parameter models that beat published BERT-large and 6.7B GPT-3 numbers, with the limits it states itself — regularization hyperparameters do not transfer, and the transfer across depth and horizon holds only above a minimum scale. [[everett2024scaling]] extend the measurement to NanoDO decoder-only Transformers from 9.9 million to 26.8 billion parameters on C4, at fixed batch size, depth and 50,000 steps, with Adam: with the full-alignment per-layer exponents and tuned constants the power-law exponent of the optimal base learning rate against model dimension is $-0.05$ for the standard parameterization, $-0.02$ for the neural tangent one and $-0.06$ for muP, and the standard parameterization with the embedding learning rate of order one and the hidden and readout learning rates of order one over the width outperforms muP — a 15.3-billion-parameter model beating the largest 26.8-billion-parameter muP model with 57 per cent as many parameters. The source's own caveats: the theory derives the maximum stable rates in the infinite-width limit for an MLP at batch size one, as its setup assumes; alignment, measured by the log alignment ratio, is intermediate and dynamic, so the exponents are choices within a space and not the only stable ones; the results are at fixed batch size and depth, and the source says the impact of parameter scaling on stability needs more work.

The measured side of the batch scaling starts with [[goyal2017accurate]]: [[ResNet-50]] on ImageNet, minibatches from 64 to 64k, the learning rate proportional to the minibatch and a gradual warmup, validation error stable from 64 to about 8k, rising beyond 8k and diverging beyond 64k. [[smith2018decay]] replace decays of the learning rate by growth of the batch at the same number of epochs and find the curves coincide. [[mccandlish2018empirical]] measure the gradient noise scale on tasks from Atari to Dota 2 and language modelling and find the critical batch size predicted by it, with the caveats of their Section 2.4: the picture is local and short-sighted, the simplified scale ignores the Hessian, and the measured ratio of the scale to the critical batch size varies by about an order of magnitude between tasks. The compute-optimal allocations are fitted power laws over ranges of models and budgets, and the two sources disagree on the exponents — $0.73$ against $0.50$ for the model size — with [[hoffmann2022training]] attributing part of the difference to the fixed learning-rate schedule of [[kaplan2020scaling]]; both say the exponents hold only within the ranges they fitted.

## Relation to other ideas

The width-scaling side of the learning rate is the subject of [[Parametrizations and scaling limits]] and [[Maximal update parametrization]]; this page is what the scalings buy in practice — a learning rate tuned once transfers — and [[everett2024scaling]] is the most recent word on whether muP is the only parametrization that transfers. The batch-size side is [[Batch size and learning rate scaling]], which records the linear and square-root rules, the warmup the linear rule needs (see also [[Learning rate schedules and warmup]]) and the alternative of holding the covariance of the update fixed instead of the noise scale. The noise itself is the subject of [[SGD noise]], whose scale is what the critical batch size measures.

The learning rate is bounded above by stability: a step is stable only while the sharpness of the loss stays below $2/\eta$, which is the [[Edge of stability|edge of stability]] of [[Sharpness]]; this page links to the two ideas without comparing them. The alignment-general stability theory of [[everett2024scaling]] bounds stability differently — it derives the maximum stable learning rate of each layer as a function of the alignment variables, under the requirement that the activations keep constant scale and the logits at most constant scale throughout training — and it says nothing about the sharpness of the loss. The scaling laws that tell where the loss goes as the model and the data grow are on [[Neural scaling laws]]; the compute-optimal allocations above are the joint statement of those laws with the batch-size rule, and the batch size in [[kaplan2020scaling]]'s allocation is the critical batch size their Section 5.1 defines, which the paper measures directly and finds roughly predicted by the gradient noise scale of [[mccandlish2018empirical]]. The technique behind the width scalings is Tensor Programs ([[yang2020tensor]], [[yang2021tensor]]), which computes the infinite-width limit of any architecture whose forward and backward passes are expressible as a Netsor program; the feature-learning classification that the maximal update parametrization rests on is proved for multilayer perceptrons trained by stochastic gradient descent ([[yang2021feature]]), not for the architectures in use.