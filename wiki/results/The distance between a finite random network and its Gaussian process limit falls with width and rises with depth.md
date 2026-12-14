---
type: result
summary: In random fully connected ReLU networks, the maximum mean discrepancy to the Gaussian process limit falls as the width grows, and at equal width it is larger, and convergence slower, as the depth grows.
rigor: empirical
provenance: published
source: "[[matthews2018gaussian]]"
locator: "Section 4, Figure 2, and the paragraph after it"
assumes: ["[[Gaussian initialization of a fully connected network]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [data, target, objective, algorithm]
about: ["[[Finite-width corrections]]"]
review: draft
---

Random fully connected networks with the ReLU activation, drawn from the Gaussian initialization of [[matthews2018gaussian]], were compared with their [[Neural network Gaussian process (definition)|neural network Gaussian process]] limits by the squared maximum mean discrepancy, over $10$ inputs standard normal in four dimensions, $2000$ networks per setting against $2000$ samples of the corresponding Gaussian process marginal, and $20$ repetitions, with weight variance $0.8$ and bias variance $0.2$. Two findings are reported from Figure 2:

- For each fixed depth, the discrepancy between the network and its Gaussian process analogue falls as the width grows, for each of the three width functions studied: the identity, where every hidden layer has the same width, the largest-last width function, whose widths grow with depth (50, 100, 150 in the source's three-layer example at $n = 50$), and the largest-first width function, whose widths shrink with depth (150, 100, 50), the widest layer nearest the inputs.
- At the same number of hidden units per layer, the MMD distance between the networks and their Gaussian process analogue is higher when the network has more hidden layers; and, as the source states it on its own, the rate of convergence to the Gaussian process is slower as the number of hidden layers is increased.

```quote
We see that for each fixed depth the network converges towards the corresponding Gaussian process as the width increases. For the same number of hidden units per layer, the MMD distance between the networks and their Gaussian process analogue becomes higher as depth increases. The rate of convergence to the Gaussian process is slower as the number of hidden layers is increased.
```

## Method

The source measures the squared maximum mean discrepancy between samples of $2000$ random networks and $2000$ samples of the corresponding Gaussian process, with an unbiased estimator and an RBF kernel of length scale $1/2$; a calibration pair of Gaussian processes with length scales $l$ and $2l$, $l = \sqrt{8}$, is plotted alongside (Section 4 and Figure 2 of the source). The widths are varied along the three width functions of Definition 3 of the source, which are the rows of Figure 2, and the number of hidden layers is varied with them: the experiment was run with different numbers of hidden layers and with each of the three width functions.

## Remarks

- The finding is an empirical measurement of convergence, not a rate theorem: [[Wide fully connected networks converge to a Gaussian process]] proves the limit but says nothing about how fast it is reached.
- The source reports the slower convergence with depth as a measurement at these settings; it does not prove that the rate degrades with depth.
- The experiment is at initialization: no network is trained, and no data, target or objective enters. The parts of the setup the source does not report are listed under `unreported`.