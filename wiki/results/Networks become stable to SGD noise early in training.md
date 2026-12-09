---
type: result
summary: "Vision networks on MNIST, CIFAR-10 and ImageNet become stable to SGD noise early in training: from that point on, copies forked at step k end at linearly connected minima, however the SGD noise differs."
rigor: empirical
provenance: published
source: "[[frankle2020linear]]"
locator: "Section 3"
about: ["[[Linear mode connectivity]]"]
uses: ["[[Error barrier]]", "[[Linear mode connectivity (definition)]]", "[[Stochastic gradient descent with momentum]]"]
models: []
architectures: ["[[Convolutional networks]]"]
assumes: ["[[Stochastic gradient descent with momentum]]"]
unreported: [data, target]
review: draft
---

[[frankle2020linear]] repeat the instability analysis from the state of the network at step $k$ of training: train the network to step $k$, make two copies, train the copies to completion with different samples of SGD noise, and measure the [[Error barrier|error barrier]] along the segment between the final copies. In all the cases the source measures, the test barrier decreases as $k$ increases and ends below 2%, and the step at which this happens is early in training:

- ResNet-20 and VGG-16 (SGD with momentum) on CIFAR-10 become stable at iterations 2000 and 1000, that is after 3% and 1.5% of training.
- ResNet-50 and Inception-v3 (SGD with momentum) on ImageNet become stable at epochs 18 (20% into training) and 28 (16%), measured on the test set.
- Training the copies for the full number of steps of the original run, with the learning-rate schedule reset, rather than for only the steps that remain, leaves the barrier indistinguishable: the shorter training time of the copies does not play a role.

From the step at which a network becomes stable, the outcome of optimization is determined to a linearly connected minimum: whatever the sample of SGD noise, the final copies are joined by a segment of low error.

```quote
That is, we train a network for $k$ steps, make two copies, train them to completion with different samples of SGD noise, and linearly interpolate (Figure 1 right). We do so for many values of $k$, assessing whether there is a point after which the outcome of optimization is determined to a linearly connected minimum regardless of SGD noise. [...] In all cases, test set instability decreases as $k$ increases, culminating in stable networks. The steps at which networks become stable are early in training. For example, they do so at iterations 2000 for ResNet-20 and 1000 VGG-16; in other words, after 3% and 1.5% of training, SGD noise does not affect the final linearly connected minimum. ResNet-50 and Inception-v3 become stable later: at epoch 18 (20% into training) and 28 (16%), respectively, using the test set.
```

## Method

For each step $k$ the barrier is the maximum test error along the segment between the two final copies minus their mean, averaged over three initializations and three data orders (nine combinations), with the interpolation evaluated at 30 evenly spaced values. The networks and hyper-parameters are those of the source's Table 1. The source also reports that, for ResNet-20 and VGG-16, the copies forked from a stable step remain linearly connected at every epoch of their training, so that the two follow the same trajectory up to linear interpolation.

## Remarks

- The result is empirical. The barrier is measured below 2% by the criterion of [[frankle2020linear]], not at zero, and the source does not prove that every pair of SGD noise realizations gives a connected pair.
- At the steps at which the networks become stable they have not fully converged: at iteration 2000 the test error of ResNet-20 is about 25% against a final 8.3%, and at iteration 1000 that of VGG-16 is about 20% against a final 6.3% (Appendix B of the source).
- The distance between the weights of the two final copies stays substantial after stability: for ResNet-20 from iteration 2000 it is more than half the distance the network travels during all of training (Appendix B of the source).
- The data sets are MNIST, CIFAR-10 and ImageNet; the paper does not give the stability step for other data sets, so `data` and `target` are left unreported. The networks are randomly initialized (Algorithm 1 of the source) and the four networks the note's claims are about are trained with [[Stochastic gradient descent with momentum]] (Table 1 of the source); LeNet on MNIST, the one network trained with Adam, is not among the claims, so the note assumes the SGD optimizer alone; the training loss is not named in the paper, so `objective` is left unreported.
