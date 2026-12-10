---
type: result
summary: In random fully connected ReLU networks, the maximum mean discrepancy to the Gaussian process limit falls as the width grows, and at equal width it is larger, and convergence slower, as the depth grows.
rigor: empirical
provenance: published
source: "[[matthews2018gaussian]]"
locator: "Section 4, Figure 2"
assumes: ["[[Gaussian initialization of a fully connected network]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [data, target, objective, algorithm]
about: ["[[Finite-width corrections]]"]
review: draft
---

Random fully connected networks with the ReLU activation, drawn from the Gaussian initialization of [[matthews2018gaussian]], were compared with their [[Neural network Gaussian process (definition)|neural network Gaussian process]] limits by the squared maximum mean discrepancy, over 2000 networks per setting and 20 repetitions, with weight variance $0.8$ and bias variance $0.2$ and inputs standard normal in four dimensions. Two findings are reported from Figure 2:

- For each fixed depth, the discrepancy between the network and its Gaussian process analogue falls as the width grows, for each of the three width functions studied (the identity, where every hidden layer has the same width, and the largest-first and largest-last width functions, where the widths grow with depth).
- At the same number of hidden units per layer, the discrepancy is larger when the network has more hidden layers, and the rate of convergence to the Gaussian process is slower as the number of hidden layers increases.

## Method

The source measures the squared maximum mean discrepancy between samples of $2000$ random networks and $2000$ samples of the corresponding Gaussian process, with an unbiased estimator and an RBF kernel of length scale $1/2$; a calibration pair of Gaussian processes with length scales $l$ and $2l$, $l = \sqrt{8}$, is plotted alongside (Section 4 and Figure 2 of the source). The widths are varied along the three width functions of Definition 3 of the source, and the depth is varied across the rows of Figure 2.

## Remarks

- The finding is an empirical measurement of convergence, not a rate theorem: [[Wide fully connected networks converge to a Gaussian process]] proves the limit but says nothing about how fast it is reached.
- The source reports the slower convergence with depth as a measurement at these settings; it does not prove that the rate degrades with depth.
- The experiment is at initialization: no network is trained, and no data, target or objective enters. The parts of the setup the source does not report are listed under `unreported`.