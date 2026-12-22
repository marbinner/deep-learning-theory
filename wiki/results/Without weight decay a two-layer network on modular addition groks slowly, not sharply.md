---
type: result
summary: "Without weight decay, a two-layer ReLU network trained close to gradient flow on addition modulo 97 fits early, and its test accuracy rises from about 0% to 100% while the summed learning rates grow from 10^(10^2) to 10^(10^4)."
rigor: empirical
provenance: published
source: "[[lyu2023dichotomy]]"
locator: "Appendix B.1 and Figure 4"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Two-layer ReLU network with a bias and an unnormalized readout]]", "[[Homogeneous network]]", "[[Kaiming normal initialization of a fully connected ReLU network]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[Gradient descent (definition)]]"]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
supports: ["[[Grokking arises when a network first fits in the lazy regime and leaves it late]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Train the two-layer ReLU network of [[Enlarging the initialization or reducing the weight decay delays the sharp transition of a two-layer ReLU network on modular addition]] on addition modulo $P = 97$ without weight decay, by full-batch gradient descent with steps small enough to stay close to gradient flow. The network still groks. Training accuracy converges early. Test accuracy then rises slowly from about 0% to 100%, while the training time $t$, the sum of the learning rates used so far, grows from $10^{10^2}$ to $10^{10^4}$.

With weight decay the change is sharp and happens at about $10^7$ steps.

```quote
We empirically show that training two-layer neural nets without weight decay indeed leads to grokking, but the transition is no longer sharp. More specifically, we use the same setting as in Section 2 but with weight decay $\lambda=0$. [...] It is shown that a very quick convergence in training accuracy occurs in the early phase, but the test accuracy improves extremely slowly in the late phase: the test accuracy slowly transitions from $\sim 0\%$ to $100\%$ as $t$ increases from $10^{10^{2}}$ to $10^{10^{4}}$. In contrast, Figure 2 shows that training with weight decay leads to a sharp transition when the number of steps is $\sim 10^{7}$.
```

## Method

The setting is that of the source's Section 2: width 1024, 40% of the pairs, the cross-entropy loss, one-hot inputs and the hidden layer with a bias. Two things change. The weight decay is zero, and the learning rate is a constant divided by the current training loss, because a constant rate makes the loss fall very slowly late in training. The source chooses the constant small, so that noise and instability of training are not a hidden regularizer.

The horizontal axis of the figure is the sum of the learning rates. Since the rate grows as the loss falls, this sum reaches such sizes in a number of steps that the source does not give. The delay is measured in test accuracy, and the source gives no number of seeds.

## Remarks

- The comparison with weight decay mixes two clocks. The run without weight decay is timed by summed learning rates and the run with it by steps at a constant rate, so the two times cannot be compared as numbers. What the source compares is the shape of the rise.
- It supports the explanation by a lazy start in one clause: a network can leave its early solution without weight decay. The tangent kernel is not measured, and the source only names a kernel phase as a possible cause of the early fit.
- The source attributes the late rise to the drift of homogeneous networks towards a large margin, which needs no weight decay. It does not measure the margin. It notes that this drift is very slow already in linear logistic regression.
- The weight norm is not reported. The source sets the run against the claim that a non-zero weight decay is crucial for grokking, but the run does not show how the norm moves before the test accuracy rises.
