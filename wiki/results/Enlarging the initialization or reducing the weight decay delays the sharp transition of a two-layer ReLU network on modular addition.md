---
type: result
summary: "In a two-layer ReLU network trained by full-batch gradient descent on addition modulo 97, the late jump in test accuracy comes later when the initial weights are scaled up from 1 to 100 times, and when the weight decay is smaller."
rigor: empirical
provenance: published
source: "[[lyu2023dichotomy]]"
locator: "Section 2 and Figure 2"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Two-layer ReLU network with a bias and an unnormalized readout]]", "[[Homogeneous network]]", "[[Kaiming normal initialization of a fully connected ReLU network]]", "[[Zero output at initialization]]", "[[Cross-entropy loss]]", "[[Weight decay (definition)]]", "[[Gradient descent (definition)]]"]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
supports: ["[[Grokking arises when a network first fits in the lazy regime and leaves it late]]", "[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]", "[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Train a two-layer ReLU network of width $m = 1024$ on [[Modular arithmetic task (definition)|modular addition]] with modulus $P = 97$ and 40% of the pairs, by full-batch gradient descent on the [[Cross-entropy loss|cross-entropy loss]]. With the initialization of He et al. and weight decay $\lambda = 10^{-4}$, training accuracy reaches 100% in $10^6$ steps while test accuracy is close to random guessing. After ten times as many steps, test accuracy jumps to 100%.

- **Initialization.** When the initial weights are scaled up by a factor from 1 to 100, with the second layer started at zero, the jump comes later.
- **Weight decay.** A larger weight decay makes the jump come earlier and a smaller one makes it come later. Above a small threshold, training accuracy itself collapses in the end.

```quote
Figure 2 successfully reproduces the grokking phenomenon: the training accuracy reaches $100\%$ in $10^{6}$ steps while the test accuracy remains close to random guessing, but after training for one additional order of magnitude in the number of steps, the test accuracy suddenly jumps to $100\%$. [...] Results in Figure 2 show that the sharp transition in test accuracy is delayed when $\alpha$ increases from $1$ to $100$. [...] We observe that increasing weight decay makes the transition happen earlier. However, when weight decay surpasses a small threshold, the regularization strength can become so strong that it even hinders the optimization of the training loss and causes the training accuracy to collapse eventually. [...] Conversely, as weight decay decreases, the grokking phenomenon becomes more significant because now it takes more time for the test accuracy to exhibit the sharp transition.
```

## Method

The input is the concatenation of the one-hot vectors of the two residues. The network has a bias in the hidden layer and one output for each residue. The learning rate is 0.002 and the weight decay of the base run is $10^{-4}$.

The source calls the initialization the standard He initialization and cites the paper for it, without writing out the distribution. In the sweep over the initialization, it is multiplied by the factor and the weights of the second layer are set to zero, so that the output is zero at the start. The source does this because a large output at the start makes training unstable. In the sweep over the weight decay the other settings are kept. The scales and values of weight decay in between are shown in the figure only, and the source gives no number of seeds.

The delay is measured in test accuracy. The source shows no curve of the test loss for this experiment.

## Remarks

- All three explanations that the result supports predict both effects, so it does not separate them. In the form of [[lyu2023dichotomy]], the lazy phase ends at a time that is inversely proportional to the weight decay and grows with the logarithm of the initial scale. A slow drift of the norm takes a time of the same form. So does the fall to a critical norm of [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]: it takes longer from a higher start and under a smaller weight decay.
- The source asks why there should be a critical norm for such networks at all: a homogeneous network can represent the same classifiers at every norm (Section 2).
- The source reports neither the tangent kernel nor the weight norm for this experiment, and it does not fit the time of its theorem, the logarithm of the scale divided by the weight decay, to these runs. ReLU networks are outside that theorem ([[Large initialization and small weight decay give a sharp change from kernel to max-margin bias]]).
- Without weight decay the jump is no longer sharp: [[Without weight decay a two-layer network on modular addition groks slowly, not sharply]].
