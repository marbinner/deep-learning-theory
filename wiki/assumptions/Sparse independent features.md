---
type: assumption
summary: The paper's synthetic features are sparse, zero with probability $\pi_0$ and otherwise uniform on an interval, each carries an importance weight in the loss, and in the uniform experiments they are independent.
axis: [data, objective]
source: "[[elhage2022superposition]]"
locator: "Experiment Setup and Computation in Superposition"
review: draft
---

The paper assumes its features are sparse, that there are more features than neurons, and that features vary in importance. Feature $i$ is zero with probability $\pi_0$ and is otherwise drawn uniformly from an interval: $[0,1]$ in the reconstruction experiments, and $[-1,1]$ in the absolute-value experiment; the paper says the uniform choice is arbitrary and that an exponential or power law would also be natural. Feature $i$ has an importance $\iota_i$, the weight of its squared error in the loss. In the uniform-superposition experiments the features are furthermore identical: independent, equally important and equally sparse.

```quote
We make three major assumptions: [...] Feature Sparsity: In the natural world, many features seem to be sparse in the sense that they only rarely occur. [...] More Features Than Neurons: There are an enormous number of potentially useful features a model might represent. [...] Features Vary in Importance: Not all features are equally useful to a given task. [...] The choice to have features distributed uniformly is arbitrary. An exponential or power law distribution would also be very natural. [...] where all features are identical: independent, equally important and equally sparse. [...] Our loss is weighted mean squared error weighted by the feature importances
```

> [!notation]
> - $\pi_0$ — the sparsity: the probability that a feature is zero.
> - $\iota_i$ — the importance of feature $i$: the weight of its squared error in the loss.

## Remarks

The paper writes `S` for the probability that a feature is zero; this page writes $\pi_0$ because $S$ is the training sample in this wiki's notation. Sparsity increases as $\pi_0 \to 1$, and the paper often reports the activation density $1-\pi_0$ instead.

The paper states independence of the features only for the uniform experiments, where all features are identical: independent, equally important and equally sparse. It raises the general case as an open question, asking how superposition changes if features are not independent and whether superposition packs features more efficiently if they are anti-correlated. This page keeps its name because the experiments it is used for are the uniform ones.
