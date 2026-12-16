---
type: result
summary: In measured runs on MNIST models, the forward gradient takes about 0.55 to 0.65 times the runtime of backpropagation per optimization step and stays below 1 up to 100 layers.
rigor: empirical
provenance: published
source: "[[baydin2022gradients]]"
locator: "Sections 5.3-5.6"
assumes: ["[[MNIST]]", "[[Forward gradient]]", "[[Fully connected ReLU network of width 1024 for forward gradient scalability]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

In the source's runtime measurements on MNIST models, the ratio of forward-gradient runtime to backpropagation runtime is $0.555$ for multinomial logistic regression, $0.592$ for a three-layer multilayer perceptron of widths $1024,1024,10$, and $0.649$ for a convolutional network with four convolutional layers followed by two linear layers. For the multilayer perceptron with linear layers of width $1024$, the ratio stays below $0.6$ up to ten layers and rises slightly above $0.8$ at one hundred layers, and the source reports virtually no difference in memory consumption between the two methods.


```quote
The ratios $R_{f}/R_{b}=0.555$ and $T_{f}/T_{b}=0.553$ indicate that the forward gradient is roughly twice as fast as backpropagation in both runtime and loss performance.
[...]
In this model architecture, we observe the runtime costs of the forward gradient and backpropagation relative to the base runtime as $R_{f}=2.468$ and $R_{b}=4.165$, and the relative measure $R_{f}/R_{b}=0.592$ on average.
[...]
$R_{f}/R_{b}=0.649$ represents a significant benefit for the forward AD runtime with respect to backpropagation.
[...]
We also observe that forward gradients remain favorable for the whole range of layer sizes considered, with the $R_{f}/R_{b}$ ratio staying below 0.6 up to ten layers and going slightly over 0.8 at 100 layers. Importantly, there is virtually no difference in memory consumption between the two methods.
```

## Method

The source measures runtime of a minibatch forward pass with and without derivative computation and parameter update, then forms the ratio of forward-gradient runtime to backpropagation runtime on the same architecture and hyperparameters. The experiments use mini-batch size 64 and learning rate decay in all experiments except the test-function experiments. The logistic regression, multilayer perceptron and convolutional network run on MNIST. The depth-scaling experiment varies the number of layers from 1 to 100 in a width-1024 multilayer perceptron without biases, while memory usage is recorded alongside runtime.

## Remarks

- The source reports that the runtime advantage converts to a loss-per-time advantage in some settings: for example the CNN reaches the backpropagation reference validation loss in $0.514$ of its time, and a multilayer perceptron run at learning rate $2\times10^{-4}$ reaches it in $0.211$ of its time.
- The source notes that forward gradient has nearly the same memory consumption as backpropagation in these experiments, and that the relative runtime advantage narrows as the number of layers grows, though it remains favorable at 100 layers.
- The measurements are wall-clock runtime ratios on the source's hardware and implementation, not a theorem about asymptotic cost.
