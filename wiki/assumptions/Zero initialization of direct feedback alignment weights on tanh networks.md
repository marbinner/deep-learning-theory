---
type: assumption
summary: In the tanh networks of Nokland's experiments the forward weights and biases of feedback alignment and direct feedback alignment start at zero, while the random feedback weights are sampled uniformly.
axis: initialization
source: "[[nokland2016direct]]"
locator: "Section 4"
review: draft
---

For feedback alignment and direct feedback alignment in the experiments with tanh hidden units, the forward weights and biases are initialized to zero; the random feedback weights are sampled uniformly with bound equal to the inverse square root of the fan-out.

```quote
Several feed-forward networks were trained on MNIST and CIFAR to compare the performance of DFA with FA and BP. The experiments were performed with the binary cross-entropy loss and optimized with RMSprop [14]. For the MNIST dropout experiments, learning rate with decay and training time was chosen based on a validation set. For all other experiments, the learning rate was roughly optimized for BP and then used for all methods. The learning rate was constant for each dataset. Training was stopped when training error reached 0.01% or the number of epochs reached 300. A mini-batch size of 64 was used. No momentum or weight decay was used. The input data was scaled to be between 0 and 1, but for the convolutional networks, the data was whitened. For FA and DFA, the weights and biases were initialized to zero, except for the ReLU networks. For BP and/or ReLU, the initial weights and biases were sampled from a uniform distribution in the range $[-1/\sqrt{fanin},1/\sqrt{fanin}]$.
The random feedback weights were sampled from a uniform distribution in the range $[-1/\sqrt{fanout},1/\sqrt{fanout}]$.
```

## Remarks

The source says zero initialization is not required for asymmetric feedback and reports an experiment where direct feedback alignment turns its alignment criterion positive from a bad initial condition. For ReLU networks the source uses uniform initialization instead, because a ReLU unit with zero incoming weights and bias has zero derivative.
