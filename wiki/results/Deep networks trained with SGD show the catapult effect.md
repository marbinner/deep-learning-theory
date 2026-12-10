---
type: result
summary: In fully connected, convolutional and residual ReLU networks trained with SGD on MNIST and CIFAR, the source reports that between $2/\lambda_0$ and $4/\lambda_0$ the loss spikes early while the curvature falls, and training then converges.
rigor: empirical
provenance: published
source: "[[lewkowycz2020large]]"
locator: "Sections 3.1 and 3.2, Figure 3"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[Squared loss]]", "[[Stochastic gradient descent (definition)]]"]
about: ["[[Catapult mechanism]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

For a three-hidden-layer fully connected ReLU network of width 2048 trained on MNIST with SGD, and a Wide ResNet 28-10 trained on [[CIFAR-10]] with SGD, the source reports the following early-time behaviour, with $\lambda_0$ the top eigenvalue of the empirical neural tangent kernel at initialization:

- For learning rates $\eta < 2/\lambda_0$, the top kernel eigenvalue $\lambda$ is independent of the learning rate and constant throughout training.
- For $2/\lambda_0 < \eta < 4/\lambda_0$, the loss initially increases before converging — the transient takes fewer than ten steps — and $\lambda$ decreases during training to below $2/\eta$; in the Wide ResNet example $\lambda$ initially increases before reaching its stable value.
- The source measures $\lambda_t$ at a fixed physical time — $t\cdot\eta = 250$ for the fully connected network and $t\cdot\eta = 30$ for the Wide ResNet — as a function of $\eta$, against the solvable model's phase transitions at $2/\lambda_0$ and $4/\lambda_0$; the critical learning rate is $6.25$ for the fully connected network on MNIST and $0.18$ for the Wide ResNet on CIFAR-10, and training diverges above the model's $4/\lambda_0$. The maximum learning rate in these experiments is larger than $4/\lambda_0$; the source reports a maximum of about $12/\lambda_0$ as a good predictor of the maximum learning rate of ReLU networks and conjectures that value to be typical of them.
- The optimal test accuracy over the learning rates tried is achieved above $2/\lambda_0$ and close to the maximum learning rate, under both a fixed number of steps and a fixed physical time with a learning-rate decay at the end, wherever the accuracy varies with the learning rate (a fully connected network on 512 samples of MNIST, a convolutional network and a Wide ResNet on [[CIFAR-10]]); under a fixed compute budget the source reports the best performance always in the catapult phase. For the convolutional network at fixed physical time the accuracy is flat up to the maximum learning rate, with no correlation between the curvature measure and generalization.
- On [[CIFAR-100]], with the same Wide ResNet and label smoothing, larger learning rates do better once the models are compared at the same physical time; the source reports the critical learning rate of that run as $\approx 0.4$ and its late-time performance, but no early-time dynamics.


```quote
For learning rates $\eta<\eta_{\rm crit}$, we find that $\lambda$ is independent of the learning rate and constant throughout training, as expected in the lazy phase. [...] In these and other experiments involving ReLU networks, we find that $\eta_{\rm max}\approx 12/\lambda_{0}$ is a good predictor of the maximum learning rate [...] We conjecture that this is the typical maximum learning rate of networks with ReLU non-linearities. [...] Figure 3 also shows the loss initially increasing before converging in the catapult phase, confirming another prediction of the model. This transient behavior is very short, taking less than 10 steps to complete.
```

## Method

The fully connected network of the early-time experiments has three hidden layers of width 2048 with ReLU activations, trained on MNIST with SGD without momentum, batch size 512, NTK normalization and weight standard deviation $\sqrt{2}$; the curvature is measured as the top eigenvalue of the empirical neural tangent kernel on batches of several hundred samples, computed by Lanczos' algorithm and averaged over batches. The Wide ResNet of those experiments is trained on CIFAR-10 with SGD without momentum, batch size 128, LeCun initialization with weight standard deviation $\sqrt{2}$ and no $L_2$ regularization — the source's figure caption calls it a Wide ResNet 28-10 while its supplement calls the same run 28-18. The generalization experiments use two other settings: the Wide ResNet of Figure 5 has batch size 1024, $L_2$ regularization of $5 \times 10^{-4}$, LeCun initialization with weight standard deviation $1$, data augmentation and the mean squared error loss normalized by the number of classes, and the CIFAR-100 run adds label smoothing and $L_2$ regularization of $2.5 \times 10^{-5}$. Every experiment that compares learning rates uses the same seed at initialization, and the source considers one such initialization unless it states otherwise.

## Remarks

- The source states this as a prediction of its solvable model tested empirically beyond the regime where it is guaranteed to hold (Section 3), not as a theorem about these networks; the theory covers a one-hidden-layer linear network (see [[The curvature of the one-sample linear network falls during the catapult phase]]).
- The observations are for SGD; the source expects the phases to shift towards smaller learning rates when the evolution is noise dominated (footnote of Section 3), and its theoretical framework is full-batch gradient descent.
- The source trains with the mean squared error loss in every experiment, including for the classification tasks, with one-target encoding.
- The conjecture that optimal performance lies in the catapult phase is the source's conjecture, supported by its experiments; the source notes that the fixed-compute stopping condition biases the comparison in favour of large learning rates, and controls for it by comparing at a fixed physical time. For the convolutional network at fixed physical time the accuracy is flat up to the maximum learning rate, and the source reports no correlation there between its curvature measure and generalization, so that experiment does not locate an optimum.
- The catapult band this note describes is $2/\lambda_0 < \eta < \approx 12/\lambda_0$ for these networks, not the $2/\lambda_0 < \eta < 4/\lambda_0$ of [[Learning rate above the initial stability threshold]], which is the solvable model's band; the source treats $4/\lambda_0$ as the model's maximum and reports the networks' maximum higher. This note names no condition on the regime because it reports all three phases — constant curvature below $2/\lambda_0$, the catapult between the two, divergence above the maximum — rather than the run under one condition.
- The MNIST experiments have no condition note in the wiki yet; the source's MNIST settings are stated in the text above.
- The source reports its initializations — NTK normalization for the MNIST networks, LeCun initialization for the CIFAR networks (Appendix A) — but it varies none of them: every comparison of learning rates holds the initialization fixed, and the source says architecture, non-linearity, weight parameterization and regularization do not significantly affect its conclusion without studying how the result depends on the initialization. That part of the setup is therefore a gap in the note, not something the source leaves unstated.
- The Wide ResNet is a convolutional residual network, and the source reports these phases for fully connected, convolutional and residual architectures (Section 1.3). The wiki has no architecture note for residual networks — [[Residual connections]] is a concept and [[Residual connection]] a definition — so the property names the two architecture notes that exist and this Remark records the third family.
