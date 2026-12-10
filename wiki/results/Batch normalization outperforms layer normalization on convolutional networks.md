---
type: result
summary: In preliminary experiments with convolutional networks, layer normalization speeds up training over no normalization, but batch normalization does better.
rigor: empirical
provenance: published
source: "[[ba2016layer]]"
locator: "Section 6.7"
unreported: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Normalization layers]]"]
review: draft
---

In preliminary experiments with convolutional networks, layer normalization trains faster than a network without normalization, and batch normalization does better than layer normalization. The paper reports the comparison in a short paragraph, without numbers, and does not give the architecture, the data or the training settings.

```quote
We have also experimented with convolutional neural networks. In our preliminary experiments, we observed that layer normalization offers a speedup over the baseline model without normalization, but batch normalization outperforms the other methods. [...] We think further research is needed to make layer normalization work well in ConvNets.
```

## Method

The paper says only that the experiments are preliminary and that the comparison is with the baseline without normalization and with batch normalization; it reports no architecture, dataset, optimizer or accuracy. The explanation it offers is that the hidden units of a convolutional layer near the boundary of the image have different statistics from the rest, so the assumption that all units of a layer contribute similarly, which layer normalization relies on, does not hold there.

## Remarks

- The finding is a comparison of training speed, not of final accuracy, and the paper gives no measurement of either.
- It is the one place in the paper where layer normalization is compared with batch normalization on an architecture other than a recurrent or a fully connected network.
- The paper's recommendation is that further work is needed to make layer normalization work well in convolutional networks.
